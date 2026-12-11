//! Port-owned synchronous fanout. Whole UDP port jobs are claimed in
//! descending last-same-phase cost order. Every live viewer belongs to
//! exactly one job, regardless of world position or visibility membership.
use super::{add_totals,AffineTiles,Player};
use crate::view::View;
use std::{cmp::Reverse,sync::{OnceLock,atomic::{AtomicU64,AtomicUsize,Ordering}},time::Instant};

fn measured()->bool{
    static ENABLED:OnceLock<bool>=OnceLock::new();
    *ENABLED.get_or_init(||match std::env::var("TIDE_PORT_COST").as_deref().unwrap_or("work"){
        "work"=>false,"elapsed"=>true,
        v=>panic!("unknown TIDE_PORT_COST={v}; use work or elapsed"),
    })
}

// Compare measured per-view cost from the same phase. Scale by current
// population so join/leave churn does not leave a permanently stale weight.
fn elapsed_weight(sample:u64,previous:usize,current:usize,fallback:u64)->u64{
    if sample==0||previous==0{return fallback;}
    ((sample as u128*current as u128)/previous as u128).min(u64::MAX as u128) as u64
}

#[derive(Default)]
pub(super) struct PortPhase{
    ports:Vec<Vec<usize>>,
    locations:Vec<Option<(usize,usize)>>,
    weights:Vec<[u64;4]>,
    observed:Vec<AtomicU64>,
    elapsed:Vec<[u64;4]>,
    sampled_population:Vec<[usize;4]>,
    elapsed_observed:Vec<AtomicU64>,
    order:Vec<usize>,
}

#[inline]
fn morton(x:f32,y:f32)->u32{
    // The authoritative 25-unit terrain grid covers 400x400 cells.
    // Interleave nine bits per coordinate, independent of socket ownership.
    fn spread(mut n:u32)->u32{
        n&=0x1ff;
        n=(n|(n<<8))&0x0000ff00ff;
        n=(n|(n<<4))&0x000f0f0f;
        n=(n|(n<<2))&0x00333333;
        (n|(n<<1))&0x00555555
    }
    spread((x/25.0).clamp(0.0,399.0) as u32)
        |(spread((y/25.0).clamp(0.0,399.0) as u32)<<1)
}
impl PortPhase{
    pub(super) fn join(&mut self,slot:usize,port:usize){
        if self.ports.len()<=port{
            self.ports.resize_with(port+1,Vec::new);
            self.weights.resize(port+1,[0;4]);
            self.observed.resize_with(port+1,AtomicU64::default);
            self.elapsed.resize(port+1,[0;4]);
            self.sampled_population.resize(port+1,[0;4]);
            self.elapsed_observed.resize_with(port+1,AtomicU64::default);
        }
        if self.locations.len()<=slot{self.locations.resize(slot+1,None);}
        assert!(self.locations[slot].is_none(),"duplicate port-phase viewer");
        let pos=self.ports[port].len();
        self.ports[port].push(slot);
        self.locations[slot]=Some((port,pos));
    }
    pub(super) fn close(&mut self,slot:usize){
        let (port,pos)=self.locations[slot].take().expect("registered port-phase viewer");
        let list=&mut self.ports[port];
        assert_eq!(list.swap_remove(pos),slot);
        if pos<list.len(){self.locations[list[pos]]=Some((port,pos));}
        if list.is_empty(){self.weights[port]=[0;4];self.elapsed[port]=[0;4];self.sampled_population[port]=[0;4];}
    }
    pub(super) fn prepare(&mut self,players:&[Option<Player>],tick:u32){
        // Resort infrequently, so adjacent viewers reuse geometry and wire
        // rows without paying a sort on every 50 ms publication.
        if tick%16==0{
            for (port,slots) in self.ports.iter_mut().enumerate(){
                slots.sort_unstable_by_key(|&slot|{
                    let p=players[slot].as_ref().expect("live port-phase viewer");
                    (morton(p.x,p.y),slot)
                });
                for (i,&slot) in slots.iter().enumerate(){self.locations[slot]=Some((port,i));}
            }
        }
        let phase=(tick%4) as usize;
        self.order.clear();
        self.order.extend((0..self.ports.len()).filter(|&p|!self.ports[p].is_empty()));
        let use_elapsed=measured();
        self.order.sort_unstable_by_key(|&p|{
            let n=self.ports[p].len();
            let cold=n as u64*64;
            let work=self.weights[p][phase].max(cold);
            // Cold estimate uses 2 microseconds per viewer, in the same
            // units as measured samples. Never mix nanoseconds and bytes.
            let cost=if use_elapsed{elapsed_weight(self.elapsed[p][phase],self.sampled_population[p][phase],n,(n as u64).saturating_mul(2000))}else{work};
            Reverse((cost,n,p))
        });
        for &p in &self.order{self.observed[p].store(0,Ordering::Relaxed);}
    }
    pub(super) fn run<F,H,G>(&mut self,views:&mut[View],tick:u32,process:&F,flush_port:&H,finish:&G)->(u64,usize)
    where F:Fn(usize,&mut View)->(u64,usize)+Sync,H:Fn(usize)+Sync,G:Fn()+Sync{
        let tiles=AffineTiles::new(views);
        let next=AtomicUsize::new(0);
        let ports=&self.ports;
        let order=&self.order;
        let observed=&self.observed;
        let elapsed_observed=&self.elapsed_observed;
        let use_elapsed=measured();
        let totals=rayon::broadcast(|_|{
            let mut total=(0,0);
            loop{
                let job=next.fetch_add(1,Ordering::Relaxed);
                let Some(&port)=order.get(job)else{break};
                let started=use_elapsed.then(Instant::now);
                let mut cost=(0,0);
                for &slot in &ports[port]{
                    // SAFETY: join/close enforce unique membership and
                    // each job is claimed exactly once. The immutable
                    // directory and exclusive views borrow live until join.
                    cost=add_totals(cost,unsafe{tiles.visit(slot,1,process)});
                }
                flush_port(port);
                if let Some(started)=started{
                    elapsed_observed[port].store(started.elapsed().as_nanos().min(u64::MAX as u128) as u64,Ordering::Relaxed);
                }
                observed[port].store(
                    (ports[port].len() as u64).saturating_mul(64)
                        .saturating_add(cost.1 as u64).saturating_add(cost.0/32),
                    Ordering::Relaxed);
                total=add_totals(total,cost);
            }
            finish();
            total
        }).into_iter().fold((0,0),add_totals);
        let phase=(tick%4) as usize;
        for &p in &self.order{
            self.weights[p][phase]=self.observed[p].load(Ordering::Relaxed);
            if use_elapsed{
                // Latest same-phase measurement reacts to hotspot migration.
                // Each port is claimed once and the broadcast joins first.
                self.elapsed[p][phase]=self.elapsed_observed[p].load(Ordering::Relaxed);
                self.sampled_population[p][phase]=self.ports[p].len();
            }
        }
        totals
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn port_phase_owns_each_live_slot_once_after_reuse(){
        let mut plan=PortPhase::default();
        plan.join(0,2);plan.join(1,2);plan.join(2,0);
        plan.close(0);plan.join(0,1);plan.close(2);
        plan.join(3,1);plan.join(2,2);
        assert_eq!(plan.ports,vec![vec![],vec![0,3],vec![1,2]]);
        for (port,slots) in plan.ports.iter().enumerate(){
            for (pos,&slot) in slots.iter().enumerate(){
                assert_eq!(plan.locations[slot],Some((port,pos)));
            }
        }
        let players=vec![None,None,None,None];
        plan.weights[1][1]=100;plan.weights[2][1]=500;
        plan.prepare(&players,1);
        assert_eq!(plan.order,vec![2,1]);
        let mut views:Vec<View>=(0..4).map(|_|View::default()).collect();
        let hits:[AtomicUsize;4]=Default::default();
        let flushed:[AtomicUsize;3]=Default::default();
        let total=plan.run(&mut views,1,&|slot,_|{
            hits[slot].fetch_add(1,Ordering::Relaxed);
            (32,1)
        },&|port|{flushed[port].fetch_add(1,Ordering::Relaxed);},&||{});
        assert_eq!(total,(128,4));
        assert!(hits.iter().all(|n|n.load(Ordering::Relaxed)==1));
        assert_eq!(flushed.map(|n|n.into_inner()),[0,1,1]);
        assert_eq!(plan.weights[1][1],132);
        assert_eq!(plan.weights[2][1],132);
    }
    #[test]
    fn elapsed_cost_scales_and_saturates(){
        assert_eq!(elapsed_weight(1000,10,20,5),2000);
        assert_eq!(elapsed_weight(1000,10,5,5),500);
        assert_eq!(elapsed_weight(0,10,20,5),5);
        assert_eq!(elapsed_weight(1000,0,20,5),5);
        assert_eq!(elapsed_weight(u64::MAX,1,2,5),u64::MAX);
    }
    #[test]
    fn morton_key_distinguishes_all_cells(){
        let mut seen=vec![false;1<<18];
        for y in 0..400{for x in 0..400{
            let k=morton(x as f32*25.0+12.5,y as f32*25.0+12.5) as usize;
            assert!(!seen[k]);seen[k]=true;
        }}
    }
}
