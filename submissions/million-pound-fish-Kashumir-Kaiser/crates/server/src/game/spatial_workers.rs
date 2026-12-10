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
        #[cfg(debug_assertions)]
        {
            // Validate the exact publication consumed by the unsafe visit.
            assert_eq!(self.offsets.first(), Some(&0));
            assert!(self.offsets.windows(2).all(|w| w[0] <= w[1]));
            let mut visited = vec![false; views.len()];
            for job in &self.jobs {
                assert!(!std::mem::replace(&mut visited[job.slot], true));
            }
            assert!(visited.iter().zip(&self.keys).all(|(&seen,&key)| seen == (key != ABSENT)));
        }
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

#[cfg(test)]
mod tests{
    use super::*;
    use crate::game::World;
    use crate::net::{ConnShared,Peer};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize,Ordering};
    use tide::map::TerrainMap;
    #[test]
    fn spatial_owned_radix_matches_stable_morton_order(){
        let mut rng=tide::rng::SplitMix64(7821);
        for n in [0,1,31,1024,20000]{
            let jobs:Vec<_>=(0..n).map(|slot|Job{key:rng.below(1<<18),slot}).collect();
            let mut want=jobs.clone();
            want.sort_unstable_by_key(|j|j.order());
            let mut scratch=vec![Job::default();n];
            let mut actual=vec![Job::default();n];
            radix(&jobs,&mut scratch,0);radix(&scratch,&mut actual,9);
            assert_eq!(actual,want);
        }
    }

    #[test]
    fn event_indexed_schedule_matches_reference_after_churn(){
        use crate::game::spatial_index::Mode;
        let mut w=World::new(42,TerrainMap::open());
        w.spatial_index=Some(SpatialIndex::new(Mode::Event));
        let peer=Peer::Tcp(Arc::new(ConnShared{out:Default::default(),kill:Default::default()}));
        for i in 1..=128u32{w.join(i,peer.clone(),format!("J{i}"));}
        let mut a=SpatialWorkers::new(4);
        let mut b=SpatialWorkers::new(4);
        for tick in 0..40u32{
            if tick==10{
                w.event(crate::net::NetEv::Close{conn:30});
                w.join(1000,peer.clone(),"Replacement".into());
            }
            if tick==15{w.event(crate::net::NetEv::Close{conn:40});}
            if tick==20{w.join(1001,peer.clone(),"New".into());}
            for (slot,p) in w.players.iter_mut().enumerate(){
                let Some(p)=p else{continue;};
                if tick%5==0&&slot%3==0{
                    p.x=(p.x+25.).min(10000.);
                    w.spatial_index.as_mut().unwrap().after_step(slot,p,&w.axis_table);
                }
                w.views[slot].work_hint=64+(slot%7) as u64*300;
            }
            let threads=if tick<24{4}else{6};
            a.prepare(&w.players,&w.views,tick,threads);
            b.prepare_indexed(&w.players,&w.views,tick,threads,w.spatial_index.as_ref().unwrap());
            assert_eq!(a.keys,b.keys);
            assert_eq!(a.jobs,b.jobs);
            assert_eq!(a.cuts,b.cuts);
            assert_eq!(a.offsets,b.offsets);
            assert_eq!(a.rebuilds,b.rebuilds);
            w.spatial_index.as_mut().unwrap().finish_tick();
        }
    }

    #[test]
    fn spatial_owned_visits_live_slots_once_and_reuses_unchanged_ranges(){
        let mut w=World::new(42,TerrainMap::open());
        let peer=Peer::Tcp(Arc::new(ConnShared{out:Default::default(),kill:Default::default()}));
        let n=513usize;
        for i in 0..n{
            w.join(i as u32,peer.clone(),format!("T{i}"));
            let p=w.players[i].as_mut().unwrap();
            p.x=5001.+(i%3) as f32;p.y=5001.;
            w.views[i].work_hint=64+(i%17) as u64*300;
        }
        // Synthetic empty slots test scheduling only; no world
        // simulation or identity lookup is performed in this test.
        for i in (0..n).step_by(19){w.players[i]=None;}
        for workers in [1usize,3,6,8]{
            let pool=rayon::ThreadPoolBuilder::new().num_threads(workers).build().unwrap();
            let mut plan=SpatialWorkers::new(4);
            pool.install(||{
                plan.prepare(&w.players,&w.views,0,workers);
                let live=w.players.iter().flatten().count();
                let rebuilds=plan.rebuilds;
                let saved=plan.offsets.clone();
                let cuts=plan.cuts.clone();
                plan.prepare(&w.players,&w.views,1,workers);
                assert_eq!(plan.rebuilds,rebuilds);
                assert_eq!(plan.offsets,saved);assert_eq!(plan.cuts,cuts);
                let finishes=AtomicUsize::new(0);
                let visits:Vec<_>=(0..n).map(|_|AtomicUsize::new(0)).collect();
                let owners:Vec<_>=(0..n).map(|_|AtomicUsize::new(usize::MAX)).collect();
                let result=plan.run(&mut w.views,&|slot,_|{
                    visits[slot].fetch_add(1,Ordering::Relaxed);
                    owners[slot].store(rayon::current_thread_index().unwrap(),Ordering::Relaxed);
                    (1,slot)
                },&||{finishes.fetch_add(1,Ordering::Relaxed);});
                assert_eq!(result.0,live as u64);
                assert_eq!(finishes.load(Ordering::Relaxed),workers);
                for i in 0..n{assert_eq!(visits[i].load(Ordering::Relaxed),usize::from(w.players[i].is_some()));}
                for worker in 0..workers{
                    for job in &plan.jobs[plan.offsets[worker]..plan.offsets[worker+1]]{
                        assert_eq!(owners[job.slot].load(Ordering::Relaxed),worker);
                    }
                }
                // Crossing cell boundaries invalidates the order;
                // removing a slot must remove exactly its one job.
                let moved=w.players[1].as_mut().unwrap();
                moved.x=if moved.x<6000.{7000.}else{5000.};
                plan.prepare(&w.players,&w.views,4,workers);
                assert_eq!(plan.rebuilds,rebuilds+1);
                let keys:Vec<_>=plan.jobs.iter().map(|j|j.order()).collect();
                assert!(keys.windows(2).all(|p|p[0]<p[1]));
                assert_eq!(plan.jobs.len(),live);
            });
        }
    }
}
