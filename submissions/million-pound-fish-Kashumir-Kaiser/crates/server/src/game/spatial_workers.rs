//! Persistent spatial owner ranges over authoritative slots.
//! Immutable Morton-key cuts are reused across ticks; only moved/joined/
//! departed viewer cells require a rebuilt order. The owner schedule is
//! not the subject grid and never limits any viewer's AOI.
use super::{add_totals,AffineTiles,Player,View,spatial_index::SpatialIndex};

const ABSENT:u32=u32::MAX;
const RADIX:usize=512; // two 9-bit passes cover all 400x400 cells
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Job{key:u32,slot:usize}
impl Job{
    #[inline] fn order(self)->(u32,usize){(self.key,self.slot)}
}
const END:(u32,usize)=(u32::MAX,usize::MAX);

fn radix(input:&[Job],output:&mut[Job],shift:usize){
    debug_assert_eq!(input.len(),output.len());
    let mut next=[0usize;RADIX];
    for j in input{next[(j.key as usize>>shift)&(RADIX-1)]+=1;}
    let mut at=0;
    for n in &mut next{let count=*n;*n=at;at+=count;}
    for &j in input{
        let bucket=(j.key as usize>>shift)&(RADIX-1);
        output[next[bucket]]=j;next[bucket]+=1;
    }
}

pub(super) struct SpatialWorkers{
    interval:u32,
    workers:usize,
    keys:Vec<u32>,
    indexed_epoch:Option<u64>,
    jobs:Vec<Job>,
    scratch:Vec<Job>,
    cuts:Vec<(u32,usize)>,
    offsets:Vec<usize>,
    prefix:Vec<u64>,
    proposed:Vec<(u32,usize)>,
    proposed_offsets:Vec<usize>,
    #[cfg(test)]
    rebuilds:usize,
}
impl Default for SpatialWorkers{
    fn default()->Self{
        let interval=std::env::var("TIDE_FAN_SPATIAL_REBALANCE").ok().map(|v|v.parse::<u32>()
            .expect("TIDE_FAN_SPATIAL_REBALANCE integer")).unwrap_or(8);
        assert!(matches!(interval,4|8|16|32),"TIDE_FAN_SPATIAL_REBALANCE must be 4,8,16 or 32");
        Self::new(interval)
    }
}
impl SpatialWorkers{
    fn new(interval:u32)->Self{
        Self{interval,workers:0,keys:Vec::new(),indexed_epoch:None,jobs:Vec::new(),scratch:Vec::new(),
            cuts:Vec::new(),offsets:Vec::new(),prefix:Vec::new(),proposed:Vec::new(),
            proposed_offsets:Vec::new(),
            #[cfg(test)]
            rebuilds:0}
    }
    pub(super) fn interval(&self)->u32{self.interval}

    fn publish_ranges(jobs:&[Job],cuts:&[(u32,usize)],offsets:&mut Vec<usize>){
        offsets.clear();offsets.push(0);
        for &cut in cuts{
            offsets.push(jobs.partition_point(|j|j.order()<cut));
        }
        offsets.push(jobs.len());
    }
    fn max_load(prefix:&[u64],offsets:&[usize])->u64{
        offsets.windows(2).map(|w|prefix[w[1]]-prefix[w[0]]).max().unwrap_or(0)
    }

    pub(super) fn prepare(&mut self,players:&[Option<Player>],views:&[View],tick:u32,workers:usize){
        self.prepare_inner(players,views,tick,workers,None);
    }
    pub(super) fn prepare_indexed(&mut self,players:&[Option<Player>],views:&[View],tick:u32,workers:usize,spatial:&SpatialIndex){
        self.prepare_inner(players,views,tick,workers,Some(spatial));
    }
    fn prepare_inner(&mut self,players:&[Option<Player>],views:&[View],tick:u32,workers:usize,spatial:Option<&SpatialIndex>){
        assert!(workers>0);
        assert_eq!(players.len(),views.len());
        let reset=self.workers!=workers;
        let mut dirty=reset||self.keys.len()!=players.len();
        self.keys.resize(players.len(),ABSENT);
        self.workers=workers;
        // No job list rebuild for movement within the same base cell.
        // Slot reuse in the same cell is also valid: the job is a slot,
        // never an identity, and its new View is initialized by join().
        if let Some(s)=spatial{
            let delta=self.indexed_epoch==Some(s.previous_epoch());
            let update=|slot:usize,key:&mut u32|{
                let now=s.base_cell(slot).map_or(ABSENT,crate::view::spatial_order_cell);
                let changed=*key!=now;*key=now;changed
            };
            if delta{
                for &slot in s.changed(){dirty|=update(slot,&mut self.keys[slot]);}
            }else{
                for (slot,key) in self.keys.iter_mut().enumerate(){dirty|=update(slot,key);}
            }
            self.indexed_epoch=Some(s.epoch());
        }else{
            self.indexed_epoch=None;
            for (key,p) in self.keys.iter_mut().zip(players){
                let now=p.as_ref().map_or(ABSENT,|p|crate::view::spatial_order(p.x,p.y));
                dirty|=*key!=now;*key=now;
            }
        }
        if reset{
            self.cuts.clear();self.cuts.resize(workers-1,END);
        }
        if dirty{
            self.jobs.clear();
            self.jobs.extend(self.keys.iter().enumerate().filter_map(|(slot,&key)|
                (key!=ABSENT).then_some(Job{key,slot})));
            self.scratch.resize(self.jobs.len(),Job::default());
            radix(&self.jobs,&mut self.scratch,0);
            radix(&self.scratch,&mut self.jobs,9);
            Self::publish_ranges(&self.jobs,&self.cuts,&mut self.offsets);
            #[cfg(test)]
            {self.rebuilds+=1;}
        }
        if !reset&&tick%self.interval!=0{return;}
        // Previous smoothed measured work hints represent both geometry
        // and serialization. The cost of a new viewer is nonzero.
        self.prefix.clear();self.prefix.push(0);
        let mut total=0u64;
        for job in &self.jobs{
            total=total.saturating_add(views[job.slot].work_hint.max(64));
            self.prefix.push(total);
        }
        if workers==1||self.jobs.is_empty(){return;}
        let ideal=total.div_ceil(workers as u64);
        let old=Self::max_load(&self.prefix,&self.offsets);
        if !reset&&old<=ideal.saturating_add(ideal/4){return;}
        // Contiguous ranges preserve spatial locality; a dense cell
        // can still be split by stable ascending slot order. Pick the
        // closest prefix weight to each ideal cumulative boundary.
        self.proposed.clear();
        for i in 1..workers{
            let target=((total as u128*i as u128)/workers as u128) as u64;
            let mut pos=self.prefix.partition_point(|&cost|cost<target);
            pos=pos.min(self.jobs.len());
            if pos>0&&target.saturating_sub(self.prefix[pos-1])<=self.prefix[pos].saturating_sub(target){
                pos-=1;
            }
            self.proposed.push(self.jobs.get(pos).map_or(END,|j|j.order()));
        }
        Self::publish_ranges(&self.jobs,&self.proposed,&mut self.proposed_offsets);
        let new=Self::max_load(&self.prefix,&self.proposed_offsets);
        // Avoid cache churn from small or noisy predicted improvements.
        if reset||(new<old&&old-new>=old.div_ceil(8)){
            std::mem::swap(&mut self.cuts,&mut self.proposed);
            std::mem::swap(&mut self.offsets,&mut self.proposed_offsets);
        }
    }

    pub(super) fn run<F,G>(&self,views:&mut[View],process:&F,finish:&G)->(u64,usize)
    where F:Fn(usize,&mut View)->(u64,usize)+Sync,G:Fn()+Sync{
        assert_eq!(self.workers,rayon::current_num_threads());
        debug_assert_eq!(self.offsets.len(),self.workers+1);
        debug_assert_eq!(self.offsets.last().copied(),Some(self.jobs.len()));
        let tiles=AffineTiles::new(views);
        rayon::broadcast(|ctx|{
            let worker=ctx.index();
            let mut totals=(0,0);
            for job in &self.jobs[self.offsets[worker]..self.offsets[worker+1]]{
                // SAFETY: prepare enumerates each live slot exactly once;
                // stable radix only permutes jobs. Disjoint contiguous
                // job ranges are assigned to unique broadcast indices.
                // No borrow survives visit(), and the broadcast joins.
                totals=add_totals(totals,unsafe{tiles.visit(job.slot,1,process)});
            }
            finish();
            totals
        }).into_iter().fold((0,0),add_totals)
    }
}
