// Logical backlog limits do not bound resident memory. Meter capacity before
// growth, including the old allocation while a ring may be moving.
use std::sync::atomic::AtomicUsize;
const GIB:usize=1<<30;
static LIMIT_BYTES:AtomicUsize=AtomicUsize::new(8usize.saturating_mul(GIB));
static LIVE_BYTES:AtomicUsize=AtomicUsize::new(0);
static PEAK_BYTES:AtomicUsize=AtomicUsize::new(0);
static STORAGE_REJECTS:AtomicU64=AtomicU64::new(0);
static OUTSIDE_PEAK:AtomicUsize=AtomicUsize::new(0);

#[derive(Default)]
pub(crate) struct Lease(usize);
impl Lease{
    pub(crate) fn grow(&mut self,n:usize)->bool{self.claim(n,false)}
    fn claim(&mut self,n:usize,priority:bool)->bool{
        if n==0{return true}
        let limit=LIMIT_BYTES.load(Ordering::Acquire);
        let limit=if priority{limit}else{limit.saturating_sub(CONTROL_KEEP.load(Ordering::Acquire))};
        match LIVE_BYTES.fetch_update(Ordering::AcqRel,Ordering::Acquire,|v|
            v.checked_add(n).filter(|&next|next<=limit)){
            Ok(old)=>{
                self.0+=n;
                if old+n>PEAK_BYTES.load(Ordering::Relaxed){PEAK_BYTES.fetch_max(old+n,Ordering::Relaxed);}
                true
            }
            Err(_)=>{STORAGE_REJECTS.fetch_add(1,Ordering::Relaxed);false}
        }
    }
    fn resize_down(&mut self,n:usize){
        if n>=self.0{return}
        LIVE_BYTES.fetch_sub(self.0-n,Ordering::AcqRel);self.0=n;
    }
    fn fund(&mut self,n:usize,ticket:&mut Lease)->bool{
        if self.grow(n){return true}
        if ticket.0<n{return false}
        ticket.transfer(self,n);
        true
    }
    fn transfer(&mut self,to:&mut Self,n:usize){
        assert!(self.0>=n);
        self.0-=n;to.0+=n;
    }
}
impl Drop for Lease{fn drop(&mut self){self.resize_down(0);}}

#[cfg(target_os="linux")]
fn proc_kib(path:&str,key:&str)->Option<usize>{
    std::fs::read_to_string(path).ok()?.lines().find_map(|line|
        line.strip_prefix(key)?.split_whitespace().next()?.parse::<usize>().ok()?.checked_mul(1024))
}

// Lifetime telemetry must not turn a resolved allocator spike into a permanent cap.
#[derive(Default)]
struct Samples{
    outside:[usize;5],next:usize,last:Option<Instant>,
}
impl Samples{
    fn limit(&mut self,old:usize,host:usize,live:usize,outside:usize,free:usize,fresh:bool,valid:bool)->usize{
        if fresh&&valid{
            self.outside[self.next]=outside;
            self.next=(self.next+1)%self.outside.len();
        }
        // An intra-second retry may lower the limit, never age the window.
        let high=self.outside.iter().copied().max().unwrap_or(0).max(outside);
        let guard=host/8;
        let bound=host.saturating_sub(high).saturating_sub(guard)
            .min(live.saturating_add(free.saturating_sub(guard)));
        let step=if fresh&&valid{host/32}else{0};
        bound.min(old.saturating_add(step))
    }
}
#[cfg(target_os="linux")]
fn cgroup_room()->Option<(usize,usize)>{
    use std::path::PathBuf;
    // Look at the process group and its ancestors under a v2 mount.
    let root=PathBuf::from("/sys/fs/cgroup");
    if !root.join("cgroup.controllers").try_exists().ok()?{
        return if root.join("memory.max").try_exists().ok()?{None}else{Some((usize::MAX,usize::MAX))}
    }
    let membership=std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let path=membership.lines().find_map(|s|s.strip_prefix("0::/"))?;
    let mut dir=root.clone();
    for component in path.split('/').filter(|v|!v.is_empty()){
        if component==".."||component=="."{return None}
        dir.push(component);
    }
    let mut ceiling=usize::MAX;
    let mut free=usize::MAX;
    loop{
        let file=dir.join("memory.max");
        if file.try_exists().ok()?{
            let raw=std::fs::read_to_string(file).ok()?;
            if raw.trim()!="max"{
                let limit=raw.trim().parse::<usize>().ok()?;
                let current=std::fs::read_to_string(dir.join("memory.current")).ok()?.trim().parse::<usize>().ok()?;
                ceiling=ceiling.min(limit);
                free=free.min(limit.saturating_sub(current));
            }
        }else if dir!=root{return None}
        if dir==root{break}
        dir.pop();
    }
    Some((ceiling,free))
}

pub(crate) fn refresh_storage(tick:u32){
    if tick%20==0||tick==1{sample_memory(tick);}
}
fn sample_memory(tick:u32){
    #[cfg(target_os="linux")]
    {
        static HISTORY:OnceLock<Mutex<Samples>>=OnceLock::new();
        let mut history=HISTORY.get_or_init(Default::default).lock().unwrap();
        let rss=proc_kib("/proc/self/status","VmRSS:");
        let physical=proc_kib("/proc/meminfo","MemTotal:");
        let available=proc_kib("/proc/meminfo","MemAvailable:");
        let group=cgroup_room();
        let valid=rss.is_some()&&physical.is_some()&&available.is_some()&&group.is_some();
        let live=LIVE_BYTES.load(Ordering::Acquire);
        let outside=rss.unwrap_or(live).saturating_sub(live);
        let peak=OUTSIDE_PEAK.fetch_max(outside,Ordering::Relaxed).max(outside);
        let (cg,room)=group.unwrap_or((usize::MAX,usize::MAX));
        let host=16usize.saturating_mul(GIB).min(physical.unwrap_or(usize::MAX)).min(cg);
        let free=available.unwrap_or(usize::MAX).min(room);
        let old=LIMIT_BYTES.load(Ordering::Acquire);
        let now=Instant::now();
        let fresh=history.last.is_none_or(|t|now.duration_since(t)>=Duration::from_secs(1));
        if valid&&fresh{history.last=Some(now);}
        let limit=history.limit(old,host,live,outside,free,fresh,valid);
        LIMIT_BYTES.store(limit,Ordering::Release);
        if tick%600==0||tick==1{
            eprintln!("udp_storage tick={tick} rss={rss:?} rss_peak={:?} outside_peak={peak} valid={valid} free={free} guard={} limit={limit} live={live} peak={} denied={} control={} global_faults={} deferred={}",
                proc_kib("/proc/self/status","VmHWM:"),host/8,PEAK_BYTES.load(Ordering::Relaxed),STORAGE_REJECTS.load(Ordering::Relaxed),
                CONTROL_KEEP.load(Ordering::Relaxed),CONTROL_FAULTS.load(Ordering::Relaxed),DEFERRED.load(Ordering::Relaxed));
        }
    }
}

// Keep one control slot per viewer and space for one protected datagram,
// queue growth and frame metadata. Workers may also need to grow an
// already populated ring. All of this is inside the current total cap.
const CONTROL_SHARE:usize=8192;
const FRAME_BYTES:usize=19;
static CONTROL_KEEP:AtomicUsize=AtomicUsize::new(0);
static CONTROL_FAULTS:AtomicU64=AtomicU64::new(0);
static DEFERRED:AtomicU64=AtomicU64::new(0);

fn control_space(population:usize,workers:usize)->usize{
    population.saturating_mul(CONTROL_SHARE)
        .saturating_add(workers.saturating_mul(2<<20)).saturating_add(128)
}
pub(crate) fn protect_control(population:usize,workers:usize){
    CONTROL_KEEP.store(control_space(population,workers),Ordering::Release);
}

#[derive(Default)]
pub(crate) struct Broadcast{
    frame:[u8;FRAME_BYTES],
    present:bool,
    pub(crate) blocked:bool,
    remaining:AtomicUsize,
}
impl Drop for Broadcast{
    fn drop(&mut self){
        drop(Lease(*self.remaining.get_mut()));
    }
}
impl Broadcast{
    pub(crate) fn defer(bytes:&[u8])->Self{
        let mut out=Self::default();
        out.frame.copy_from_slice(bytes);out.present=true;out.blocked=true;
        out
    }
    pub(crate) fn defer_to(&self,v:&mut crate::view::View,tick:u32){
        debug_assert!(self.blocked);
        // The existing event FIFO is owned by this viewer. Its prefix
        // precedes HOTSPOT and the next tick can only append after it.
        v.events.extend_from_slice(&self.frame);
        v.quiet_tx.invalidate();
        v.quiet_tx.pending_control=true;
        v.wire_cost=WireCost{retain:true,missing:42,..Default::default()};
        v.finish_survey(tick,true,true);
        MISSED.fetch_add(1,Ordering::Relaxed);
    }
    fn ticket(&self)->Lease{
        if !self.present||self.blocked{return Lease::default()}
        self.remaining.fetch_update(Ordering::AcqRel,Ordering::Acquire,
            |remaining|remaining.checked_sub(CONTROL_SHARE)).expect("one control share per viewer");
        Lease(CONTROL_SHARE)
    }
}
#[derive(Debug)]
pub(crate) struct GlobalPressure;
fn admit_broadcast(bytes:&[u8],population:usize)->Result<Broadcast,GlobalPressure>{
    if bytes.is_empty()||population==0{return Ok(Broadcast::default())}
    let mut out=Broadcast::default();
    // The sole global producer writes one fixed-size HOTSPOT every 1200 ticks.
    out.frame.copy_from_slice(bytes);
    let amount=population.checked_mul(CONTROL_SHARE).and_then(|n|n.checked_add(128)).ok_or(GlobalPressure)?;
    let mut credit=Lease::default();
    if !credit.claim(amount,true){return Err(GlobalPressure)}
    // These bytes have moved into LIVE_BYTES. Avoid withholding the
    // same amount again when a worker requests ordinary bulk capacity.
    let _=CONTROL_KEEP.fetch_update(Ordering::AcqRel,Ordering::Acquire,|v|Some(v.saturating_sub(amount)));
    *out.remaining.get_mut()=std::mem::take(&mut credit.0);
    out.present=true;
    Ok(out)
}

pub(crate) fn control_or_retry(bytes:&[u8],population:usize,tick:u32,
    retire:impl FnOnce())->Result<Broadcast,GlobalPressure>{
    if let Ok(plan)=admit_broadcast(bytes,population){return Ok(plan)}
    retire();
    sample_memory(tick);
    admit_broadcast(bytes,population)
}
pub(crate) fn record_control_fault(tick:u32){
    CONTROL_FAULTS.fetch_add(1,Ordering::Relaxed);
    eprintln!("udp_control_pending tick={tick} live={} limit={}",LIVE_BYTES.load(Ordering::Acquire),
        LIMIT_BYTES.load(Ordering::Acquire));
}

impl Session{
    // Called only at the owner barrier during a global admission fault.
    // An ACK may be missing, so give the oldest outstanding sequence a
    // chance to complete even if all ordinary storage is accounted for.
    pub(crate) fn service_pending(&self,tick:u32,stats:&NetStats){
        if self.kill.load(Ordering::Acquire)||async_senders()!=0{return}
        let Some(socket)=sockets().get(self.sock)else{return};
        let mut data=[0u8;DGRAM_MAX];
        let (seq,n)={
            let st=self.st.lock().unwrap();
            let Some((seq,_,body))=st.out.iter().find(|&(_,sent,_)|!rel_quiet(sent,tick))else{return};
            let bytes=body.bytes();
            let ack=if tuning().split_reliable{self.mailbox.rx.recv_next.load(Ordering::Acquire)}else{st.rx.next};
            let stamp=self.snapshot.load(Ordering::Acquire);
            if stamp==tick{return}
            data[0]=K_DATA;
            for (dst,value) in data[1..17].chunks_exact_mut(4).zip([self.id,ack,stamp,st.submitted_next.max(seq+1)]){
                dst.copy_from_slice(&value.to_le_bytes());
            }
            data[18]=1;data[19]=1;
            data[DATA_HDR..DATA_HDR+4].copy_from_slice(&seq.to_le_bytes());
            data[DATA_HDR+4..DATA_HDR+REL_HDR].copy_from_slice(&(bytes.len() as u16).to_le_bytes());
            let n=DATA_HDR+REL_HDR+bytes.len();
            data[DATA_HDR+REL_HDR..n].copy_from_slice(bytes);
            (seq,n)
        };
        if socket.send_to(&data[..n],self.addr).ok()==Some(n){
            let mut st=self.st.lock().unwrap();
            st.accepted(seq,tick);
            self.mailbox.publish_next(st.submitted_next,true);
            stats.bytes_out.fetch_add(n as u64,Ordering::Relaxed);
            #[cfg(target_os="linux")]
            port_queue::account_direct(self.sock,n);
        }else{
            stats.tx_drops.fetch_add(1,Ordering::Relaxed);
        }
    }
    pub(crate) fn retire_pending(&self){
        if !tuning().split_reliable{return}
        let mut st=self.st.lock().unwrap();
        st.acknowledge_mode(self.mailbox.rx.peer_ack.load(Ordering::Acquire),tuning().ack_clear);
    }
}

// Individual slices can be separated by inline bodies. Ownership, never
// adjacency or the observed reference count, determines the one charge.
struct Slab{bytes:Vec<u8>,_lease:Lease}
impl Slab{
    fn fund(bytes:Vec<u8>,stage:&mut Lease)->Arc<Self>{
        let mut lease=Lease::default();
        stage.transfer(&mut lease,bytes.capacity()+40);
        Arc::new(Self{bytes,_lease:lease})
    }
}
impl Body{
    fn private_bytes(&self)->usize{
        match self{Self::Own(bytes)=>bytes.capacity(),_=>0}
    }
}

#[derive(Default)]
pub(crate) struct Visibility{
    bodies:Vec<Body>, storage:Lease, pub(crate) bytes:usize,
    pub(crate) failed:bool,
}
impl Visibility{
    // LEAVE bodies have at most 300 ids, INFO has at most 24 bytes.
    // Account for one boundary between the two runs of frame sizes.
    pub(crate) fn begin(&mut self,departures:usize,arrivals:usize)->bool{
        let n=departures.div_ceil(300)+arrivals.saturating_mul(24).div_ceil(REL_MAX-23);
        if !self.storage.grow(n.saturating_mul(REL_MAX+std::mem::size_of::<Body>()))||
            self.bodies.try_reserve_exact(n).is_err(){self.failed=true;}
        !self.failed
    }
    pub(crate) fn frame(&mut self,size:usize,append:impl FnOnce(&mut Vec<u8>)){
        if self.failed{return}
        if size>REL_MAX||self.bytes+size>HARD_LIMIT{self.failed=true;return}
        if self.bodies.last().is_none_or(|b|b.bytes().len()+size>REL_MAX){
            let mut bytes=Vec::new();
            if self.bodies.len()==self.bodies.capacity()||bytes.try_reserve_exact(REL_MAX).is_err(){
                self.failed=true;return
            }
            self.bodies.push(Body::Own(bytes));
        }
        let Some(Body::Own(bytes))=self.bodies.last_mut()else{unreachable!()};
        let old=bytes.len();
        append(bytes);assert_eq!(bytes.len()-old,size);self.bytes+=size;
    }
}

fn prepare_parts(events:&mut Vec<u8>,mut vis:Visibility,bcast:&Broadcast,rel:&[u8],
    options:&UdpTuning,ticket:&mut Lease)->Option<(Vec<Body>,usize,Lease)>{
    if vis.failed{return None}
    if events.is_empty()&&!bcast.present&&rel.is_empty(){
        let n=vis.bodies.len();
        return Some((vis.bodies,n,vis.storage))
    }
    let mut count=vis.bodies.len()+usize::from(bcast.present);
    for buf in [events.as_slice(),rel]{
        if buf.len()>HARD_LIMIT{return None}
        if !buf.is_empty(){split_frames(buf,|_|count+=1);}
    }
    if count==0{return Some((Vec::new(),0,vis.storage))}
    let extra=if events.is_empty(){0}else{events.capacity().max(events.len())+64};
    let room=extra+rel.len()+64+count*std::mem::size_of::<Body>();
    if !vis.storage.fund(room,ticket){return None}
    let mut parts=Vec::new();
    parts.try_reserve_exact(count).ok()?;
    split_events(events,options.rel_body,options.event_move,&mut vis.storage,|b|parts.push(b));
    parts.append(&mut vis.bodies);
    let event_count=parts.len();
    if bcast.present{parts.push(Body::copy(&bcast.frame,BodyMode::Inline));}
    split_bodies(rel,options.rel_body,&mut vis.storage,|b|parts.push(b));
    Some((parts,event_count,vis.storage))
}

impl Session{
    fn slow_peer(&self,stats:&NetStats){
        EXHAUSTED.fetch_add(1,Ordering::Relaxed);
        stats.slow_kicks.fetch_add(1,Ordering::Relaxed);
        self.request_kill();
    }
}

#[cfg(test)]
mod storage_tests{
    use super::*;
    use tide::proto::{S_INFO,S_LEAVE};
    #[test]
    fn bounded_recovery_and_invalid_measurements(){
        let mut h=Samples::default();
        let mut cap=9800;
        for _ in 0..10{
            cap=h.limit(cap,11200,0,8288,11200,true,true);
            assert_eq!(cap,1512);
        }
        for valid in [true,false]{
            cap=h.limit(cap,11200,0,121,11200,!valid,valid);
            assert_eq!(cap,1512);
        }
        for i in 1..=23{
            let before=cap;
            cap=h.limit(cap,11200,0,121,11200,true,true);
            assert!(cap<=before+350);
            assert_eq!(cap>=8093,i==23);
        }
        assert_eq!(h.limit(cap,11200,0,121,1600,true,true),200);
        assert_eq!(h.limit(200,11200,0,121,11200,true,false),200);
    }

    #[test]
    fn slab_outlives_inline_holes_until_last_owner(){
        for moved in [false,true]{
            for middle in 3..=1300usize{
                let mut buf=Vec::with_capacity(4096);
                for n in [1300,middle,1300]{
                    buf.extend_from_slice(&((n-2) as u16).to_le_bytes());
                    buf.resize(buf.len()+n-2,S_INFO);
                }
                let mut stage=Lease::default();
                assert!(stage.grow(4160));
                let mut parts=Vec::new();
                if moved{
                    split_events(&mut buf,BodyMode::Slab,EventMove::Shared,&mut stage,|b|parts.push(b));
                }else{
                    split_bodies(&buf,BodyMode::Slab,&mut stage,|b|parts.push(b));
                }
                assert_eq!(parts.len(),3);
                let slab=match &parts[0]{
                    Body::Slice{data,..}|Body::VecSlice{data,..}=>Arc::downgrade(data),
                    _=>panic!("first slice"),
                };
                let charge=if moved{4136}else{2600+middle+40};
                assert_eq!(stage.0,4160-charge);
                assert_eq!(slab.upgrade().unwrap()._lease.0,charge);
                assert_eq!(slab.strong_count(),if middle<=INLINE_BODY{2}else{3});
                let mut st=SessState{next_seq:1,submitted_next:1,..Default::default()};
                if middle%3==0{
                    parts.push(Body::copy(&[1,0,S_INFO],BodyMode::Inline));
                    assert!(st.commit_parts(&mut parts,4,1,&mut stage));
                    st.submitted_next=5;
                    st.acknowledge_mode(5,true);
                    assert!(slab.upgrade().is_none()&&st.out.is_empty());
                    continue
                }
                assert!(st.commit_parts(&mut parts,3,1,&mut stage));
                assert_eq!(st.backing.0,0);
                st.submitted_next=4;
                for ack in 2..=3{
                    st.acknowledge_mode(ack,false);
                    assert_eq!(slab.upgrade().unwrap()._lease.0,charge);
                }
                if middle%2==0{st.acknowledge_mode(4,true);}
                drop(st);
                assert!(slab.upgrade().is_none());
            }
        }
    }

    // This exercises the actual global ledger. Run alone to avoid changing
    // the allowance underneath other parallel transport tests.
    #[test]
    #[ignore="isolated process storage budget"]
    fn shared_control_under_pressure(){
        let base=LIVE_BYTES.load(Ordering::Acquire);
        let limit=LIMIT_BYTES.load(Ordering::Acquire);
        let keep=CONTROL_KEEP.load(Ordering::Acquire);
        let mut frame=[0u8;FRAME_BYTES];
        frame[0]=17;frame[2]=tide::proto::S_HOTSPOT;
        frame[3..7].copy_from_slice(&1200u32.to_le_bytes());
        for left in [0,7,8,90,91]{
            protect_control(64,8);
            LIMIT_BYTES.store(base+control_space(64,8)+left,Ordering::Release);
            let plan=admit_broadcast(&frame,64).unwrap();
            let mut peers=Vec::new();
            for i in 0..64{
                let s=delivery_tests::session();
                let mut ticket=plan.ticket();
                let (parts,events,stage)=prepare_parts(&mut Vec::new(),Visibility::default(),
                    &plan,&[],&tuning(),&mut ticket).unwrap();
                let mut st=s.st.lock().unwrap();
                assert_eq!(st.submit_ordered(Waiting{parts,events,stage},1200,&mut ticket),Ok(true));
                assert_eq!(st.out.len(),1);
                assert_eq!(st.out.iter().next().unwrap().2.bytes(),&frame);
                let mut packet=Lease::default();
                assert!(packet.fund(2048,&mut ticket));
                if i!=0{st.accepted(1,1200);}
                st.acknowledge_mode(u32::MAX,true);
                assert_eq!(st.out.len(),usize::from(i==0));
                assert!(!s.kill.load(Ordering::Relaxed));
                drop(st);peers.push(s);
            }
            drop(peers);drop(plan);
            assert_eq!(LIVE_BYTES.load(Ordering::Acquire),base);
        }
        LIMIT_BYTES.store(base,Ordering::Release);
        assert!(admit_broadcast(&frame,64).is_err());
        let mut v=crate::view::View::default();
        v.events.extend_from_slice(&[1,0,S_INFO]);
        Broadcast::defer(&frame).defer_to(&mut v,1200);
        assert_eq!(&v.events[3..],&frame);
        assert!(v.quiet_tx.pending_control);
        LIMIT_BYTES.store(limit,Ordering::Release);
        CONTROL_KEEP.store(keep,Ordering::Release);
    }

    fn wave(n:usize,width:usize)->Visibility{
        let mut v=Visibility::default();
        assert!(v.begin(0,n));
        for id in 1..=n{
            v.frame(8+width,|b|{
                b.extend_from_slice(&((6+width) as u16).to_le_bytes());
                b.push(S_INFO);b.extend_from_slice(&(id as u32).to_le_bytes());
                b.push(width as u8);b.extend_from_slice(&[65;16][..width]);
            });
        }
        assert!(!v.failed);
        v
    }
    fn commit(st:&mut SessState,v:Visibility){
        let (mut parts,count,mut budget)=prepare_parts(&mut Vec::new(),v,&Broadcast::default(),&[],&tuning(),&mut Lease::default()).unwrap();
        let pointers=parts.iter().map(|b|b.bytes().as_ptr()).collect::<Vec<_>>();
        let old=st.out.len();
        assert!(st.commit_parts(&mut parts,count,1,&mut budget));
        assert!(parts.is_empty());
        assert!(st.out.iter().skip(old).map(|(_,_,b)|b.bytes().as_ptr()).eq(pointers));
    }
    #[test]
    fn direct_visibility_rolls_back_and_reclaims_after_partial_ack(){
        let mut st=SessState{next_seq:1,submitted_next:1,..Default::default()};
        for width in [8,16,16,8]{
            let n=21999;
            commit(&mut st,wave(n,width));
            let before=st.backing.0;
            assert_eq!(st.out_bytes,n*(8+width));
            assert!(before>=st.out_bytes);
            assert_eq!(st.burst.reserved,st.out_bytes.saturating_sub(MAX_BACKLOG));
            let first=st.out.front_seq().unwrap();
            let count=st.out.len();
            let saved=st.next_seq;
            let mut rejected=wave(128,width).bodies;
            let len=rejected.len();
            assert!(!st.commit_parts(&mut rejected,len,2,&mut Lease::default()));
            assert_eq!((st.next_seq,st.out.len(),st.backing.0),(saved,count,before));
            assert_eq!(st.burst.credit.len(),count);
            st.submitted_next=st.next_seq;
            st.acknowledge_mode(first+(count/2) as u32,true);
            assert!(st.backing.0>0&&st.backing.0<before);
            st.acknowledge_mode(saved,width==16);
            assert_eq!((st.backing.0,st.rings.0,st.burst.reserved),(0,0,0));
            assert!(st.out.is_empty());
        }
    }
    #[test]
    #[ignore="isolated process RSS probe"]
    fn visibility_wave_rss(){
        let base=LIVE_BYTES.load(Ordering::Acquire);
        let sample=|label:&str|{
            #[cfg(target_os="linux")]
            eprintln!("{label} rss={:?} peak={:?} charged={}",proc_kib("/proc/self/status","VmRSS:"),
                proc_kib("/proc/self/status","VmHWM:"),LIVE_BYTES.load(Ordering::Acquire));
        };
        for width in [8,16,8,16]{
            let mut sessions=Vec::new();
            sample("before");
            for _ in 0..256{
                let mut st=SessState{next_seq:1,submitted_next:1,..Default::default()};
                commit(&mut st,wave(21999,width));
                sessions.push(st);
            }
            sample("entry");
            for st in sessions.iter_mut().take(128){
                st.submitted_next=st.next_seq;
                st.acknowledge_mode(u32::MAX,true);
                assert_eq!((st.rings.0,st.backing.0),(0,0));
            }
            sample("half acknowledged");
            drop(sessions);sample("closed");
            assert_eq!(LIVE_BYTES.load(Ordering::Acquire),base);
        }
    }
}
