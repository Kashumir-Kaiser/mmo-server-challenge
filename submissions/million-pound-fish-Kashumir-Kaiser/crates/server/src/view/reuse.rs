//! Exact stationary-neighborhood membership reuse.
//! Each cached output is the result of a real completed due phase.
//! No cached wire payload, speculative visibility, or dropped packet.
use super::*;

const COARSE:usize=100; // 4x4 base cells, 100 units per axis
const COARSE_COUNT:usize=COARSE*COARSE;
const GUARD:usize=3; // includes all 155-unit candidates and viewer tile
const MAX_DIRTY:usize=128;
const MAX_RUNS:usize=128; // per due phase, including row splits
const MAX_CACHE_ID:u32=65_536; // cap allocations independently of churn

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(super) enum Mode { Off, Stationary, Partial }
impl Default for Mode{
    fn default()->Self{
        match std::env::var("TIDE_VIEW_REUSE").as_deref().unwrap_or("off"){
            "off"=>Self::Off,"stationary"=>Self::Stationary,"partial"=>Self::Partial,
            v=>panic!("unknown TIDE_VIEW_REUSE={v}; use off, stationary or partial"),
        }
    }
}
impl Mode{
    pub(super) fn enabled(self)->bool{self != Self::Off}
    pub(super) fn name(self)->&'static str{match self {Self::Off=>"off",Self::Stationary=>"stationary",Self::Partial=>"partial"}}
    #[cfg(test)]
    pub(super) fn force(on:bool)->Self{if on {Self::Stationary} else {Self::Off}}
}

#[inline]
fn coarse(key:u32)->usize{
    let base=key as usize%(SIDE*SIDE);
    (base/SIDE/4)*COARSE+(base%SIDE/4)
}

#[derive(Clone,Copy,PartialEq,Eq)]
struct GeometryRow{key:u32,id:u32,x:u32,y:u32}
impl GeometryRow{
    #[inline]
    fn new(grid:&Grid,i:usize)->Self{
        Self{key:grid.keys[i],id:grid.ids[i],x:grid.xs[i].to_bits(),y:grid.ys[i].to_bits()}
    }
}
#[derive(Default)]
pub(super) struct Geometry{
    tick:Option<u32>,
    clock:u64,
    floor:u64,
    revisions:Vec<u64>,
    marked:Vec<u64>,
    dirty:Vec<usize>,
    // Shared current cell starts. Stale entries are harmless: consumers
    // validate the key against the current sorted grid before use.
    starts:Vec<u32>,
    layout:Option<u64>,
    previous:Vec<GeometryRow>,
    // Only lane-word starts are read. Keeping indices relative to each cell
    // avoids a hash lookup and permits exact rebasing after distant churn.
    word_epochs:Vec<u64>,
    previous_word_epochs:Vec<u64>,
}
impl Geometry{
    pub(super) fn invalidate(&mut self){self.tick=None;}
    #[inline]
    fn mark(&mut self,key:u32){
        let cell=coarse(key);
        if self.marked[cell]!=self.clock{
            self.marked[cell]=self.clock;
            self.dirty.push(cell);
        }
    }
    pub(super) fn prepare(&mut self,grid:&Grid,tick:u32){
        self.clock=self.clock.checked_add(1).expect("neighborhood epoch exhausted");
        self.revisions.resize(COARSE_COUNT,0);
        self.marked.resize(COARSE_COUNT,0);
        self.dirty.clear();
        let layout_changed=self.layout!=Some(grid.layout_epoch);
        if layout_changed{self.starts.resize(PHASES*SIDE*SIDE,u32::MAX);}
        // Same cell-key order in both snapshots. Compare the full
        // ordered sequence of stable IDs and bit-exact coordinates,
        // not a hash, count, flag byte, or global sort offset.
        let partial = grid.view_reuse == Mode::Partial;
        if partial {
            std::mem::swap(&mut self.word_epochs, &mut self.previous_word_epochs);
            self.word_epochs.resize(grid.keys.len(), 0);
        }
        let old=std::mem::take(&mut self.previous);
        let mut i=0;
        let mut j=0;
        while i<old.len()||j<grid.keys.len(){
            let a=old.get(i).map_or(u32::MAX,|r|r.key);
            let b=grid.keys.get(j).copied().unwrap_or(u32::MAX);
            let key=a.min(b);
            let ai=i;
            let bj=j;
            while i<old.len()&&old[i].key==key{i+=1;}
            while j<grid.keys.len()&&grid.keys[j]==key{j+=1;}
            if layout_changed&&bj!=j{
                self.starts[key as usize]=u32::try_from(bj).unwrap_or(u32::MAX);
            }
            let same = if partial {
                let mut unchanged = i-ai == j-bj;
                for offset in (0..j-bj).step_by(LANES) {
                    let width = LANES.min(j-bj-offset);
                    let old_width = LANES.min((i-ai).saturating_sub(offset));
                    let equal = old_width == width && (0..width).all(|lane|
                        old[ai+offset+lane] == GeometryRow::new(grid,bj+offset+lane));
                    self.word_epochs[bj+offset] = if equal {
                        self.previous_word_epochs.get(ai+offset).copied()
                            .filter(|&epoch| epoch != 0).unwrap_or(self.clock)
                    } else { self.clock };
                    unchanged &= equal;
                }
                unchanged
            } else {
                i-ai==j-bj&&(0..i-ai).all(|n|old[ai+n]==GeometryRow::new(grid,bj+n))
            };
            if !same{self.mark(key);}
        }
        // A conservative global invalidation bounds transition cost:
        // never paint thousands of overlapping dirty neighborhoods.
        if self.dirty.len()>MAX_DIRTY{
            self.floor=self.clock;
        }else{
            for &cell in &self.dirty{
                let x=cell%COARSE;let y=cell/COARSE;
                let x0=x.saturating_sub(GUARD);let x1=(x+GUARD).min(COARSE-1);
                for row in y.saturating_sub(GUARD)..=(y+GUARD).min(COARSE-1){
                    self.revisions[row*COARSE+x0..row*COARSE+x1+1].fill(self.clock);
                }
            }
        }
        // Recycle the old allocation. Layer/role/seq changes alone
        // cannot invalidate a geometry certificate.
        self.previous=old;
        self.previous.clear();
        self.previous.extend((0..grid.keys.len()).map(|i|GeometryRow::new(grid,i)));
        self.layout=Some(grid.layout_epoch);
        self.tick=Some(tick);
    }
    #[inline]
    fn cell_start(&self,grid:&Grid,key:u32)->Option<usize>{
        let start=*self.starts.get(key as usize)? as usize;
        (grid.keys.get(start)==Some(&key)).then_some(start)
    }
    pub(super) fn word_epochs(&self, tick: u32, start: usize, end: usize) -> Option<&[u64]> {
        if self.tick != Some(tick) { return None; }
        self.word_epochs.get(start..end)
    }
    fn stamp(&self,p:&Player,tick:u32,common_first:bool)->Option<Stamp>{
        if self.tick!=Some(tick)||p.id>=MAX_CACHE_ID{return None;}
        let revision=self.floor.max(self.revisions[coarse(base_cell(p.x,p.y))]);
        // Avoid allocating/building four plans during a transition.
        if self.clock-revision<PHASES as u64{return None;}
        Some(Stamp{revision,id:p.id,x:p.x.to_bits(),y:p.y.to_bits(),common_first})
    }
    #[cfg(test)]
    pub(super) fn revision(&self,x:f32,y:f32)->u64{
        self.floor.max(self.revisions[coarse(base_cell(x,y))])
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
struct Stamp{revision:u64,id:u32,x:u32,y:u32,common_first:bool}

#[derive(Clone,Copy)]
struct RelativeRun{
    key:u32,       // first cell of the segment, including phase/row
    offset:u32,    // offset within that cell
    len:u32,       // may include adjacent cells, never another row
    absolute:u32,  // current snapshot offset; rebase on layout epoch
}
#[derive(Default)]
struct PhasePlan{
    attempted:bool,
    ready:bool,
    layout:u64,
    candidates:usize,
    count:usize,
    runs:Vec<RelativeRun>,
}
impl PhasePlan{
    fn reset(&mut self){
        self.attempted=false;self.ready=false;self.runs.clear();
    }
    fn capture(&mut self,grid:&Grid,runs:&[std::ops::Range<usize>],count:usize,candidates:usize){
        if self.attempted{return;}
        self.attempted=true;
        if runs.len()>MAX_RUNS{return;}
        for run in runs{
            let mut at=run.start;
            while at<run.end{
                if self.runs.len()==MAX_RUNS{
                    self.runs.clear();return;
                }
                let key=grid.keys[at];
                let row=key as usize/SIDE;
                let stop=run.end.min(grid.rows[row+1]);
                let Some(start)=grid.reuse_geometry.cell_start(grid,key)else{self.runs.clear();return;};
                let (Ok(offset),Ok(len),Ok(absolute))=
                    (u32::try_from(at-start),u32::try_from(stop-at),u32::try_from(at))
                    else{self.runs.clear();return;};
                self.runs.push(RelativeRun{key,offset,len,absolute});
                at=stop;
            }
        }
        self.layout=grid.layout_epoch;
        self.count=count;self.candidates=candidates;self.ready=true;
    }
    fn replay(&mut self,grid:&Grid,out:&mut Vec<std::ops::Range<usize>>)->bool{
        if !self.ready{return false;}
        if self.layout!=grid.layout_epoch{
            // All relevant ordered cell contents have been certified
            // unchanged. Distant movement may shift the absolute
            // indices or insert rows between formerly adjacent runs.
            for run in &mut self.runs{
                let row=run.key as usize/SIDE;
                let Some(start)=grid.reuse_geometry.cell_start(grid,run.key)else{self.ready=false;return false;};
                let at=start+run.offset as usize;
                if grid.keys.get(at)!=Some(&run.key)||at+run.len as usize>grid.rows[row+1]{
                    self.ready=false;return false;
                }
                let Ok(absolute)=u32::try_from(at)else{self.ready=false;return false;};
                run.absolute=absolute;
            }
            self.layout=grid.layout_epoch;
        }
        out.clear();
        for run in &self.runs{
            let start=run.absolute as usize;
            append_run(out,start,start+run.len as usize);
        }
        true
    }
}

#[derive(Default)]
pub(super) struct Plans{
    stamp:Option<Stamp>,
    last:Option<u32>,
    warmed:u8,
    phases:[PhasePlan;PHASES],
}
impl Plans{
    fn begin(&mut self,stamp:Stamp,tick:u32){
        if self.stamp!=Some(stamp)||self.last.map(|t|t.wrapping_add(1))!=Some(tick){
            self.warmed=0;
            for phase in &mut self.phases{phase.reset();}
        }
        self.stamp=Some(stamp);self.last=Some(tick);
    }
}

impl View{
    // Only the dense tile path is eligible. Other geometry caches may
    // change output ordering independently; leave them on reference.
    // Dense known sets preserve the existing first-touch LEAVE order.
    fn reuse_stamp(&self,p:&Player,grid:&Grid,tick:u32)->Option<Stamp>{
        if !grid.view_reuse.enabled()||grid.shared_threshold.0!=0||grid.group_threshold.0!=0{return None;}
        if self.known.iter().any(|m|m.layout!=WordLayout::Dense||!m.sparse.is_empty())||
           self.due_next.layout!=WordLayout::Dense{return None;}
        let stamp=grid.reuse_geometry.stamp(p,tick,grid.tile_state_order.0)?;
        grid.tile_geometry(p.x,p.y,tick)?;
        Some(stamp)
    }
    pub(super) fn reuse_begin<const COUNT:bool>(&mut self,p:&Player,grid:&Grid,tick:u32)->Option<usize>{
        let Some(stamp)=self.reuse_stamp(p,grid,tick)else{
            if let Some(plans)=self.reuse_plans.as_mut(){plans.last=None;}
            return None;
        };
        let plans=self.reuse_plans.get_or_insert_with(||Box::new(Plans::default()));
        plans.begin(stamp,tick);
        // A first due refresh removes stale members and admits all
        // entry members. Subsequent near updates are a subset of those.
        // Require one completed due refresh for EVERY subject phase.
        if plans.warmed!=(1u8<<PHASES)-1{return None;}
        let plan=&mut plans.phases[tick as usize%PHASES];
        if !measure_view!(self, cached_run_ns, plan.replay(grid,&mut self.runs)){return None;}
        self.state_count=if COUNT{plan.count}else{0};
        #[cfg(test)]
        {self.reuse_hits+=1;}
        Some(plan.candidates)
    }
    pub(super) fn reuse_finish<const COUNT:bool>(&mut self,p:&Player,grid:&Grid,tick:u32,candidates:usize){
        let Some(plans)=self.reuse_plans.as_mut()else{return;};
        if plans.last!=Some(tick){return;}
        // High IDs or alternative storage can be introduced by this
        // very build. Do not certify those membership representations.
        if self.known.iter().any(|m|m.layout!=WordLayout::Dense||!m.sparse.is_empty())||
           self.due_next.layout!=WordLayout::Dense{
            plans.last=None;return;
        }
        debug_assert_eq!(plans.stamp.map(|s|s.id),Some(p.id));
        let due=tick as usize%PHASES;
        plans.warmed|=1<<due;
        let count=if COUNT{self.state_count}else{self.runs.iter().map(|r|r.len()).sum()};
        plans.phases[due].capture(grid,&self.runs,count,candidates);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn neighborhood_padding_encloses_every_relevant_cell_pair(){
        // The existing f32 cell proof pads both cell bounds by one.
        // Along any axis a 155-unit candidate has at most eight
        // base-cell indices of separation. Coarse invalidation is
        // deliberately larger, including world-edge clipped blocks.
        for a in 0..SIDE{
            for b in 0..SIDE{
                let (lo,_)=axis_bounds(a.abs_diff(b) as i32);
                if lo<=155{
                    assert!((a/4).abs_diff(b/4)<=GUARD);
                }
            }
        }
    }
}
