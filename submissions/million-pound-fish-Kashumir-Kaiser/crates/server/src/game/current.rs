//! Live cell counts are also the lookup table for fleet placement.
//! No client classification, no draws from the event or reward streams.
use tide::map::TerrainMap;
const WATER: &[u8;160000]=include_bytes!(concat!(env!("OUT_DIR"),"/surface.bin"));
#[inline]
pub(super) fn mode(x:f32,y:f32,layer:u8)->u8 {
    if layer==2{return 2}
    match WATER[TerrainMap::cell_of(x,y)] {
        b'L'|b'D'=>0,b'C'|b'd'=>3,_=>1
    }
}

const EMPTY:usize=usize::MAX;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Profile {Normal,Prepare,Burst,Recovery}
#[derive(Default,Clone,Copy)]
struct Observation{
    tick:u32,us:u64,bytes:u64,candidates:usize,live:usize,events:usize,
}
impl Observation{
    fn similar(self,other:Self)->bool{
        let close=|x:u64,y:u64|x.abs_diff(y)<=x.max(y)/8;
        self.us>0&&other.us>0&&close(self.bytes,other.bytes)
            &&close(self.candidates as u64,other.candidates as u64)
            &&close(self.live as u64,other.live as u64)
            &&close(self.events as u64,other.events as u64)
    }
}
pub(super) struct Current {
    choices:[Vec<(usize,u16,u16)>;3],
    cursor:[usize;3],
    last:Vec<u64>,
    serial:u64,
    seed:u64,
    cell:Vec<usize>,
    counts:Vec<u32>,
    occupied:Vec<usize>,
    index:Vec<usize>,

    pub(super) enabled:bool,
    pub(super) profile:Profile,
    safe:u8,
    baseline:[u64;4],
    previous:Vec<u64>,
    boxes:Vec<Occupied>,
    durations:[u64;4],
    inline_baseline:[u64;4],
    trial_load:[Observation;4],
    last_load:[Observation;4],
    inline:[[Observation;4];2],
    pub(super) input_events:usize,
    pub(super) input_us:u64,
    late_peak:[u64;4],
    pub(super) preview:Option<(f64,f64)>,
    diagnostics:bool,
    fan_us:u64,
    demand:[u64;4],
    sent:[[u64;4];16],
    service_debt:[u64;2],
    surge:bool,
    pub(super) overrun:bool,
    pub(super) queue_until:u32,
    pub(super) queue_after:u32,
    pub(super) previous_fan:u64,
    pub(super) queue_start:u32,
    ring:[u32;4],
}
impl Current {
    fn draw(&mut self)->u64 {
        self.seed=self.seed.wrapping_add(0x9e3779b97f4a7c15);
        let mut z=self.seed;
        z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
        z^(z>>31)
    }
    pub(super) fn new(seed:u64,map:&TerrainMap)->Self {
        let mut s=Self{choices:Default::default(),cursor:[0;3],last:vec![],serial:0,
            seed:seed^0x464c454554,cell:vec![],counts:vec![0;160000],
            occupied:Vec::with_capacity(160000),index:vec![EMPTY;160000],

            enabled:std::env::var("TIDE_CURRENT").as_deref()==Ok("on"),
            profile:Profile::Normal,safe:0,baseline:[0;4],previous:vec![0;160000],
            boxes:Vec::with_capacity(24000),durations:[0;4],inline_baseline:[0;4],
            trial_load:Default::default(),last_load:Default::default(),inline:Default::default(),
            input_events:0,input_us:0,late_peak:[0;4],preview:None,
            diagnostics:std::env::var("TIDE_FANOUT_COUNTERS").as_deref()==Ok("1"),fan_us:0,
            demand:[0;4],sent:[[0;4];16],service_debt:[0;2],surge:false,overrun:false,queue_until:0,queue_after:0,previous_fan:0,queue_start:0,ring:[0;4]};
        for (j,y) in (52usize..10000).step_by(140).enumerate(){
            for x in (52+80*(j%2)..10000).step_by(160) {
                if ![2*x-3,2*x+3].into_iter().all(|a|[2*y-3,2*y+3].into_iter().all(|b|{
                    let i=b/50*400+a/50;
                    WATER[i]==b'W' && map.allowed(i,0)
                })){continue}
                let id=s.last.len();s.last.push(0);
                for (k,cx) in [1625,4625,7625].into_iter().enumerate(){
                    let d=x.abs_diff(cx).pow(2)+y.abs_diff(4775).pow(2);
                    if (450*450..=3900*3900).contains(&d){
                        s.choices[k].push((id,x as u16,y as u16));
                    }
                }
            }
        }
        for k in 0..3{s.shuffle(k);}
        s
    }
    fn shuffle(&mut self,k:usize){
        for i in (1..self.choices[k].len()).rev(){
            let j=self.draw() as usize%(i+1);
            self.choices[k].swap(i,j);
        }
        self.cursor[k]=0;
    }
    pub(super) fn spawn(&mut self,hx:f64)->(f32,f32){
        let k=if hx<3125.{0}else if hx<6125.{1}else{2};
        let size=self.choices[k].len();
        if size==0{return crate::harbor::spawn(0)}
        if self.cursor[k]==size{self.shuffle(k);}
        let a=self.cursor[k];
        let mut best=(u32::MAX,u64::MAX,a);
        for i in a..size.min(a+8){
            let (id,x,y)=self.choices[k][i];
            let (x,y)=(x as usize/25,y as usize/25);
            let mut load=0;
            for r in y.saturating_sub(2)..=(y+2).min(399){
                for c in x.saturating_sub(2)..=(x+2).min(399){load+=self.counts[r*400+c];}
            }
            best=best.min((load,self.last[id],i));
            if load==0&&self.last[id]==0{break}
        }
        self.choices[k].swap(a,best.2);self.cursor[k]+=1;
        let (id,x,y)=self.choices[k][a];self.serial+=1;self.last[id]=self.serial;
        let mut offset=||((self.draw()>>48) as f32/65535.-0.5)*3.;
        (x as f32+offset(),y as f32+offset())
    }
    pub(super) fn remove(&mut self,slot:usize){
        let Some(entry)=self.cell.get_mut(slot) else{return};
        let old=std::mem::replace(entry,EMPTY);
        if old==EMPTY{return}
        self.counts[old]-=1;
        if self.counts[old]==0{
             self.previous[old]=0;let pos=std::mem::replace(&mut self.index[old],EMPTY);
            self.occupied.swap_remove(pos);
            if pos<self.occupied.len(){self.index[self.occupied[pos]]=pos;}
        }
    }
    #[inline]
    pub(super) fn update(&mut self,slot:usize,x:f32,y:f32){
        let i=TerrainMap::cell_of(x,y);
        if self.cell.len()<=slot{self.cell.resize(slot+1,EMPTY);}
        if self.cell[slot]==i{return}
        self.remove(slot);
        if self.counts[i]==0{self.index[i]=self.occupied.len();self.occupied.push(i);}
        self.cell[slot]=i;self.counts[i]+=1;
    }
    pub(super) fn workers(&self,n:usize,tick:u32)->usize{
        if !self.enabled{return n}
        if self.profile==Profile::Normal{return n.min(6)}
        if n!=8||self.surge||self.overrun||self.input_us>5000{return n}
        let phase=tick as usize%4;
        let six=self.inline[0][phase];
        let eight=self.inline[1][phase];
        // Compare the actual winning six-worker route (including split
        // handoffs) with eight on comparable recent work. Stale evidence
        // expires, so the regular burst plan is periodically reconsidered.
        if tick.wrapping_sub(six.tick)<=32&&tick.wrapping_sub(eight.tick)<=32
            &&six.similar(eight)&&six.similar(self.last_load[phase])
            &&six.us*100<eight.us*96{6}else{n}
    }
    pub(super) fn record_route(&mut self,tick:u32,workers:usize,elapsed:u64,
                               bytes:u64,candidates:usize,live:usize,queued:bool){
        let phase=tick as usize%4;
        let load=Observation{tick,us:elapsed,bytes,candidates,live,events:self.input_events};
        self.last_load[phase]=load;
        if queued{
            if !self.trial_load[phase].similar(load){self.queue_until=tick;}
        }else if workers==6||workers==8{
            self.inline[usize::from(workers==8)][phase]=load;
        }
        if self.diagnostics&&(queued||tick%101==0){
            eprintln!("route tick={tick} workers={workers} queued={queued} us={elapsed} bytes={bytes} candidates={candidates} live={live} input_events={} input_us={}",self.input_events,self.input_us);
        }
    }
    pub(super) fn pipeline(&mut self,tick:u32)->bool{
        // Bounded four-tick trial only after sustained high inline cost.
        if !self.enabled||self.input_us>5000||!matches!(self.profile,Profile::Burst|Profile::Recovery){
            self.queue_until=tick;return false
        }
        if tick>=self.queue_after&&self.fan_us>=39000&&self.previous_fan>=39000
            &&self.durations.iter().all(|&v|v>0){
            self.inline_baseline=self.durations;self.trial_load=self.last_load;
            self.queue_start=tick;self.queue_until=tick.saturating_add(4);
            self.queue_after=tick.saturating_add(120);
        }
        tick<self.queue_until
    }
    pub(super) fn feedback(&mut self,tick:u32,wait:u64,elapsed:u64){
        // Compare against the same survey phase before the trial. A faster
        // preceding queue tick is never the baseline for a different phase.
        if wait>1000||elapsed>=self.inline_baseline[tick as usize%4]||elapsed>45000{self.queue_until=tick;}
        else if tick+1==self.queue_until&&tick-self.queue_start<31{self.queue_until+=4;}
    }
    pub(super) fn observe(&mut self,tick:u32,fan:u64,late:bool,reliable:u64,affected:u64,live:usize){
        self.durations[(tick%4) as usize]=fan;self.previous_fan=self.fan_us;self.fan_us=fan;self.overrun=late;
        let avg=&mut self.demand[(tick%4) as usize];
        self.surge=affected>0 && affected*8>=live as u64 && reliable>=2*(*avg).max(1);
        *avg=(*avg*7+reliable)/8;
    }
    // Two counterfactual service budgets in bytes/tick. Neither is
    // inferred from kernel acceptance. No traffic is discarded on a forecast.
    #[cfg(target_os="linux")]
    pub(super) fn service(&mut self,tick:u32,ports:[(u64,u64,u64);16]){
        let mut offered=0;let mut accepted=0;let mut drops=0;
        let mut projected=[0u64;4];let mut high=0;
        for (p,(arrived,sent,lost)) in ports.into_iter().enumerate(){
            self.sent[p][tick as usize%4]=arrived;
            offered+=arrived;accepted+=sent;drops+=lost;
            let mut port=0;
            for (h,total) in projected.iter_mut().enumerate(){
                let v=self.sent[p][(tick as usize+h+1)%4];
                *total+=v;port+=v;
            }
            high=high.max(port);
        }
        let mut forecast=[0;2];
        for (i,cap) in [78125000u64,250000000].into_iter().enumerate(){
            let debt=(self.service_debt[i]+offered).saturating_sub(cap);
            self.service_debt[i]=debt;
            forecast[i]=projected.iter().fold(debt,|q,&a|(q+a).saturating_sub(cap));
        }
        if drops!=0||offered>accepted||forecast[0]>0||self.service_debt[0]>0{
            self.surge=true;
            if drops!=0{self.queue_until=tick;self.queue_after=tick.saturating_add(120);}
        }
        if self.diagnostics&&(tick%101==0||drops>0){
            eprintln!("service tick={tick} offered={offered} accepted={accepted} drops={drops} next={projected:?} peak_port_cycle={high} model_debt={forecast:?}");
        }
    }
    // Coordinates come from the exact publication used for this tick.
    // Keep the scheduler independent from visibility and eligibility.
    fn pressure(&mut self,points:impl Iterator<Item=(f32,f32)>,hx:f64,hy:f64)->(u64,u64,u32,bool,[u32;4],u64){
        self.boxes.clear();
        self.boxes.resize(self.occupied.len(),Occupied::default());
        for (x,y) in points{
            let i=crate::view::base_cell(x,y) as usize;
            let k=self.index[i];
            if k==EMPTY{return (0,u64::MAX/32,143,true,[0;4],0)}
            let data=&mut self.boxes[k];
            data.all.push(x,y);
            if self.counts[i]>=8{
                let child=usize::from(x>=(i%400) as f32*25.+12.5)+2*usize::from(y>=(i/400) as f32*25.+12.5);
                data.parts[child].push(x,y);
            }
        }
        let (mut lo,mut hi,mut peak,mut growing)=(0u64,0u64,0u32,false);
        let mut ring=[0u32;4];let mut crossing=0;
        let mut budget=512;
        for (k,&i) in self.occupied.iter().enumerate(){
            let n=self.counts[i];
            if self.boxes[k].all.n!=n{return (0,u64::MAX/32,143,true,ring,0)}
            peak=peak.max(n);
            let (x,y)=(i%400,i/400);
            let d=((x as f64+0.5)*25.-hx).powi(2)+((y as f64+0.5)*25.-hy).powi(2);
            ring[if d<=200.*200.{0}else if d<=350.*350.{1}else if d<=600.*600.{2}else{3}]+=n;
            let own=u64::from(n)*u64::from(n-1);
            lo+=own;hi+=own;
            self.boxes[k].local+=own;
            for r in y..=(y+3).min(399){
                let start=if r==y{x+1}else{x.saturating_sub(3)};
                for j in r*400+start..r*400+(x+4).min(400){
                    let z=self.index[j];if z==EMPTY{continue}
                    let a=&self.boxes[k];let b=&self.boxes[z];
                    let (min,max)=a.all.range(b.all);
                    let weight=2*u64::from(n)*u64::from(self.counts[j]);
                    // At most 4 ticks of continuous motion, 5 units plus
                    // rounding per step. A hint only, never a delivery filter.
                    if min<=91.*91.&&max>=9.*9.{crossing+=weight;}
                    let (low,high)=if max<2499.875{(weight,weight)}
                        else if min>2500.125{(0,0)}
                        else if budget>0&&n>=8&&b.all.n>=8{
                            budget-=1;
                            let (mut l,mut h)=(0,0);
                            for u in a.parts.iter().filter(|u|u.n>0){
                                for v in b.parts.iter().filter(|v|v.n>0){
                                    let (near,far)=u.range(*v);
                                    let w=2*u64::from(u.n)*u64::from(v.n);
                                    if far<2499.875{l+=w}
                                    if near<=2500.125{h+=w}
                                }
                            }
                            (l,h)
                        }else{(0,weight)};
                    lo+=low;hi+=high;
                    self.boxes[k].local+=high;self.boxes[z].local+=high;
                }
            }
            let local=self.boxes[k].local*13;
            growing|=local>=1048576&&local>self.previous[i];self.previous[i]=local;
        }
        (lo,hi,peak,growing,ring,crossing)
    }
    pub(super) fn plan(&mut self,points:impl Iterator<Item=(f32,f32)>,tick:u32,
            deadline:std::time::Instant,delay:u64,hx:f64,hy:f64)->Profile{
        if !self.enabled{return Profile::Normal}
        let phase=tick%1200;
        if phase==0{self.preview=None;}
        let idx=(tick%4) as usize;
        let (low,high,peak,growing,ring,crossing)=self.pressure(points,hx,hy);
        let bytes=high*13;
        let flow=ring.iter().zip(self.ring).map(|(a,b)|a.abs_diff(b)).sum::<u32>();
        let inbound=ring[0].saturating_sub(self.ring[0])+ring[1].saturating_sub(self.ring[1]);
        self.ring=ring;
        let elapsed=deadline.elapsed().as_micros() as u64;
        let serial=elapsed.saturating_sub(delay);
        self.late_peak[idx]=delay;
        let mut debt=delay;let mut worst=0;
        for h in 0..4{
            let cost=self.durations[(idx+h)%4];
            let end=debt+serial+if cost==0{self.fan_us}else{cost};
            worst=worst.max(end);
            debt=end.saturating_sub(50000);
        }
        let finish=(elapsed+self.fan_us).max(worst);
        let baseline=self.baseline[idx];
        let trigger=peak>=143||self.overrun||self.surge||finish>=45000||growing||
            (bytes>=1048576&&bytes*2>=baseline*3)||
            (flow>=64&&ring[0]+ring[1]>=143)||(inbound>=32&&crossing>=80000);
        let scheduled=tick>=1200&&phase<700;
        if !trigger&&!scheduled&&self.profile==Profile::Normal{
            self.baseline[idx]=if baseline==0{bytes}else{(7*baseline+bytes)/8};
        }
        let next=if trigger||scheduled{
            self.safe=0;Profile::Burst
        }else if matches!(self.profile,Profile::Burst|Profile::Recovery)&&self.safe<8{
            if finish<42000&&delay<1000&&flow<32{self.safe+=1}else{self.safe=0}
            if self.safe<8{Profile::Recovery}else if phase>=1196{Profile::Prepare}else{Profile::Normal}
        }else if phase>=1196{Profile::Prepare}else{Profile::Normal};
        if self.diagnostics&&(self.profile!=next||tick%101==0){
            eprintln!("current tick={tick} profile={next:?} lower={low} upper={high} peak={peak} ring={ring:?} finish_us={finish} debt_us={debt} cycle_peak_us={} preview={:?}",self.late_peak.iter().max().unwrap(),self.preview);
        }
        self.profile=next;next
    }
}

#[derive(Clone,Copy,Default)]
struct Extent {n:u32,x:f32,y:f32,r:f32,b:f32}
impl Extent{
    fn push(&mut self,x:f32,y:f32){
        if self.n==0{*self=Self{n:1,x,y,r:x,b:y};return}
        self.n+=1;self.x=self.x.min(x);self.r=self.r.max(x);self.y=self.y.min(y);self.b=self.b.max(y);
    }
    fn range(self,o:Self)->(f32,f32){
        let x=(self.x-o.r).max(o.x-self.r).max(0.);
        let y=(self.y-o.b).max(o.y-self.b).max(0.);
        let r=(self.x-o.r).abs().max((o.x-self.r).abs());
        let b=(self.y-o.b).abs().max((o.y-self.b).abs());
        (x*x+y*y,r*r+b*b)
    }
}
#[derive(Clone,Copy,Default)]
struct Occupied{all:Extent,parts:[Extent;4],local:u64}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn fleet_and_travel_modes_match_the_publication(){
        let map=TerrainMap::parse(include_str!("../../../../terrain.txt")).unwrap();
        let mut s=Current::new(42,&map);
        assert_eq!(s.choices.each_ref().map(Vec::len),[1437,1887,1433]);
        for cx in [1625.,4625.,7625.]{
            let mut seen=std::collections::HashSet::new();
            for slot in 0..1000{
                let (x,y)=s.spawn(cx);
                assert_eq!(mode(x,y,0),1);
                assert!(map.allowed_at(x,y,0));
                assert!(seen.insert(TerrainMap::cell_of(x,y)));
                s.update(slot,x,y);
            }
            for slot in 0..1000{s.remove(slot);}
            assert!(s.occupied.is_empty());
        }
        for (i,k) in WATER.iter().enumerate(){
            let (x,y)=map.centre(i);
            assert!(map.allowed(i,0));
            assert_eq!(map.allowed(i,1),*k==b'P');
            assert_eq!(map.allowed(i,2),*k==b'V');
            assert_eq!(mode(x,y,0)==1,!b"LCDd".contains(k));
            if *k==b'V'{assert_eq!(mode(x,y,2),2);}
        }
    }
    #[test]
    fn several_subthreshold_cells_trigger_immediately(){
        let mut s=Current::new(0,&TerrainMap::open());s.enabled=true;
        let mut pts=Vec::new();
        for x in [1000.,1026.]{for y in [1000.,1026.]{for _ in 0..142{
            s.update(pts.len(),x,y);pts.push((x,y));
        }}}
        let (l,h,peak,..)=s.pressure(pts.iter().copied(),7625.,4775.);
        assert_eq!((l,h,peak),(568*567,568*567,142));
        assert_eq!(s.plan(pts.into_iter(),5,std::time::Instant::now(),0,7625.,4775.),Profile::Burst);
    }
    #[test]
    fn bounds_enclose_exact_counts_with_subcells_and_reuse(){
        let mut s=Current::new(0,&TerrainMap::open());
        let mut pts=Vec::new();
        for i in 0..512{
            let x=9800.+(s.draw()%20000) as f32/100.;
            let y=9800.+(s.draw()%20000) as f32/100.;
            s.update(i,x,y);pts.push((x,y));
        }
        for i in (0..512).step_by(3){s.remove(i);s.update(i,10000.,10000.);pts[i]=(10000.,10000.);}
        let (l,h,..)=s.pressure(pts.iter().copied(),1625.,4775.);
        let mut actual=0u64;
        for (i,&(x,y)) in pts.iter().enumerate(){for &(u,v) in &pts[..i]{
            if (x-u)*(x-u)+(y-v)*(y-v)<=2500.{actual+=2;}
        }}
        assert!(l<=actual&&actual<=h);
    }
    #[test]
    fn schedule_and_feedback_do_not_skip_recovery(){
        let mut s=Current::new(42,&TerrainMap::open());s.enabled=true;
        let step=|s:&mut Current,t|s.plan(std::iter::empty(),t,std::time::Instant::now(),0,0.,0.);
        assert_eq!(step(&mut s,0),Profile::Normal);
        assert_eq!(step(&mut s,1196),Profile::Prepare);
        for t in 1200..1900{assert_eq!(step(&mut s,t),Profile::Burst);}
        for t in 1900..1907{assert_eq!(step(&mut s,t),Profile::Recovery);}
        s.overrun=true;
        assert_eq!(step(&mut s,1907),Profile::Burst);s.overrun=false;
        for t in 1908..1915{assert_eq!(step(&mut s,t),Profile::Recovery);}
        assert_eq!(step(&mut s,1915),Profile::Normal);
        s.profile=Profile::Burst;s.fan_us=41100;s.previous_fan=40000;s.durations=[43000,40500,40000,41100];
        assert!(s.pipeline(2100));s.feedback(2100,1001,39000);
        assert!(!s.pipeline(2101));
        assert!(s.pipeline(2220));
        s.feedback(2220,0,42000);
        assert!(s.pipeline(2221));
        s.feedback(2221,0,40700);
        assert!(!s.pipeline(2222));
        s.record_route(2224,6,36000,123000,4800,1024,false);
        s.record_route(2228,8,41000,122000,4800,1024,false);
        assert_eq!(s.workers(8,2232),6);
        assert_eq!(s.workers(8,2264),8);
        s.record_route(2232,8,41000,154000,4800,1024,false);
        assert_eq!(s.workers(8,2236),8);
    }
}
