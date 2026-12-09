//! Bounded single-producer/single-consumer queues. No shared producer
//! cursor, no per-message node allocation. Exactly one endpoint of each
//! kind exists; operations that advance a cursor require &mut self.
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::{Arc,atomic::{AtomicBool,AtomicUsize,Ordering}};

#[repr(align(128))]
struct Cursor(AtomicUsize);

struct Shared<T> {
    read:Cursor,
    written:Cursor,
    completed:Cursor,
    closed:AtomicBool,
    mask:usize,
    slots:Box<[UnsafeCell<MaybeUninit<T>>]>,
}
// SAFETY: only the unique Producer writes slots, only the unique Consumer
// reads them. The producer acquires read before reusing a slot; consumer
// acquires written before reading. Cursor releases publish prior access.
// No references into slot storage are returned. T crosses threads by move.
unsafe impl<T:Send> Sync for Shared<T> {}
impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let mut r=*self.read.0.get_mut();
        let w=*self.written.0.get_mut();
        while r!=w {
            // Last Arc: neither endpoint can access the remaining slots.
            unsafe {self.slots[r&self.mask].get_mut().assume_init_drop();}
            r=r.wrapping_add(1);
        }
    }
}

// Optional endpoint-local cursors. A cached peer cursor is an acquired
// frontier, never a speculative value. It may underestimate available
// space/work, so refresh it before reporting Full/Empty.
pub struct Producer<T> {
    shared:Arc<Shared<T>>,cached:bool,next:usize,peer_read:usize,
}
pub struct Consumer<T> {
    shared:Arc<Shared<T>>,cached:bool,next:usize,peer_written:usize,
}
// A progress handle has no slot access.
pub struct Progress<T> { shared:Arc<Shared<T>> }
pub enum PushError<T> { Full(T), Closed(T) }

#[cfg(test)]
pub fn channel<T:Send>(capacity:usize)->(Producer<T>,Consumer<T>,Progress<T>) {
    channel_mode(capacity,false)
}
pub fn channel_mode<T:Send>(capacity:usize,cached:bool)->(Producer<T>,Consumer<T>,Progress<T>) {
    assert!(capacity.is_power_of_two()&&(2..=1024).contains(&capacity));
    let shared=Arc::new(Shared{
        read:Cursor(AtomicUsize::new(0)),written:Cursor(AtomicUsize::new(0)),
        completed:Cursor(AtomicUsize::new(0)),closed:AtomicBool::new(false),
        mask:capacity-1,slots:(0..capacity).map(|_|UnsafeCell::new(MaybeUninit::uninit())).collect(),
    });
    (Producer{shared:shared.clone(),cached,next:0,peer_read:0},
     Consumer{shared:shared.clone(),cached,next:0,peer_written:0},
     Progress{shared})
}
impl<T> Producer<T> {
    pub fn try_push(&mut self,item:T)->Result<(),PushError<T>> {
        let s=&self.shared;
        if s.closed.load(Ordering::Acquire){return Err(PushError::Closed(item));}
        let w=if self.cached{self.next}else{s.written.0.load(Ordering::Relaxed)};
        let r=if self.cached{
            if w.wrapping_sub(self.peer_read)>s.mask{
                self.peer_read=s.read.0.load(Ordering::Acquire);
            }
            self.peer_read
        }else{s.read.0.load(Ordering::Acquire)};
        if w.wrapping_sub(r)>s.mask{return Err(PushError::Full(item));}
        // SAFETY: ring not full relative to the last acquired read
        // frontier. The consumer released every reusable slot before
        // that frontier; a stale read frontier only restricts capacity.
        unsafe {(*s.slots[w&s.mask].get()).write(item);}
        let next=w.wrapping_add(1);
        if self.cached{self.next=next;}
        s.written.0.store(next,Ordering::Release);
        Ok(())
    }
}
impl<T> Consumer<T> {
    // Fresh acquire for the arm-and-recheck sleep protocol. The
    // cached frontier is deliberately not used for this predicate.
    pub fn has_work(&self)->bool{
        let s=&self.shared;
        s.read.0.load(Ordering::Relaxed)!=s.written.0.load(Ordering::Acquire)
    }

    #[inline]
    fn take(&mut self)->Option<(T,usize)>{
        let s=&self.shared;
        let r=if self.cached{self.next}else{s.read.0.load(Ordering::Relaxed)};
        let w=if self.cached{
            if r==self.peer_written{
                self.peer_written=s.written.0.load(Ordering::Acquire);
            }
            self.peer_written
        }else{s.written.0.load(Ordering::Acquire)};
        if r==w{return None;}
        // SAFETY: acquired publication covers every slot before w;
        // consumer never advances past that frontier, and is unique.
        let item=unsafe {(*s.slots[r&s.mask].get()).assume_init_read()};
        let next=r.wrapping_add(1);
        if self.cached{self.next=next;}
        s.read.0.store(next,Ordering::Release);
        Some((item,next))
    }
    pub fn consume(&mut self,process:impl FnOnce(T))->bool{
        let Some((item,next))=self.take()else{return false;};
        // Mark completed only after send/recycle. A panic still leaves
        // the slot correctly consumed and Drop marks the receiver closed.
        process(item);
        self.shared.completed.0.store(next,Ordering::Release);
        true
    }
    // A burst publishes one completion frontier after ALL callbacks
    // return. The read frontier still advances per slot, so producer
    // capacity and object ownership are unchanged. Progress may lag,
    // but it can never claim an unfinished callback has completed.
    pub fn consume_burst(&mut self,limit:usize,mut process:impl FnMut(T))->usize{
        let mut count=0;
        let mut frontier=0;
        while count<limit{
            let Some((item,next))=self.take()else{break;};
            process(item);
            frontier=next;count+=1;
        }
        if count!=0{self.shared.completed.0.store(frontier,Ordering::Release);}
        count
    }
}
impl<T> Drop for Consumer<T> {
    fn drop(&mut self){self.shared.closed.store(true,Ordering::Release);}
}
impl<T> Progress<T> {
    // Only use this fixed-target barrier after joining all producers.
    // Acquire observes the final published cursor, including wrap.
    pub(crate) fn published(&self)->usize{
        self.shared.written.0.load(Ordering::Acquire)
    }
    pub(crate) fn completed_through(&self,target:usize)->bool{
        // Equality, not an ordered integer comparison: cursor wraps.
        // With publication frozen, completion cannot pass target.
        self.shared.closed.load(Ordering::Acquire)||
            self.shared.completed.0.load(Ordering::Acquire)==target
    }
    pub fn drained(&self)->bool {
        let s=&self.shared;
        s.closed.load(Ordering::Acquire)||
            s.completed.0.load(Ordering::Acquire)==s.written.0.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_drain_target_matches_reference_when_publication_is_frozen(){
        for cached in [false,true]{
            let (mut p,mut c,progress)=channel_mode(8,cached);
            let start=usize::MAX-5;
            p.shared.read.0.store(start,Ordering::Relaxed);
            p.shared.written.0.store(start,Ordering::Relaxed);
            p.shared.completed.0.store(start,Ordering::Relaxed);
            p.next=start;p.peer_read=start;c.next=start;c.peer_written=start;
            for count in [0usize,1,8,3,7,4,2,6]{
                for x in 0..count{assert!(p.try_push(x).is_ok());}
                let target=progress.published();
                assert_eq!(progress.completed_through(target),progress.drained());
                let mut seen=0;
                while c.consume_burst(4,|x|{
                    assert_eq!(x,seen);seen+=1;
                    assert!(!progress.completed_through(target));
                    assert!(!progress.drained());
                })!=0{
                    assert_eq!(progress.completed_through(target),progress.drained());
                }
                assert_eq!(seen,count);assert!(progress.completed_through(target));
            }
            // Preserve the reference's closed-receiver behavior.
            assert!(p.try_push(99).is_ok());
            let target=progress.published();
            assert!(!progress.completed_through(target));
            drop(c);
            assert!(progress.completed_through(target));assert!(progress.drained());
        }
    }

    #[test]
    fn burst_completion_preserves_fifo_and_never_publishes_early(){
        for cached in [false,true]{
            let (mut p,mut c,progress)=channel_mode(8,cached);
            let start=usize::MAX-3;
            p.shared.read.0.store(start,Ordering::Relaxed);
            p.shared.written.0.store(start,Ordering::Relaxed);
            p.shared.completed.0.store(start,Ordering::Relaxed);
            p.next=start;p.peer_read=start;c.next=start;c.peer_written=start;
            assert!(!c.has_work());assert_eq!(c.consume_burst(4,|_|panic!("empty")),0);
            for round in 0..100usize{
                for i in 0..8{assert!(p.try_push(round*8+i).is_ok());}
                assert!(c.has_work());
                assert_eq!(c.consume_burst(0,|_|panic!("zero limit")),0);
                for base in [0,4]{
                    let before=progress.shared.completed.0.load(Ordering::Acquire);
                    let mut seen=0;
                    assert_eq!(c.consume_burst(4,|item|{
                        assert_eq!(item,round*8+base+seen);seen+=1;
                        assert_eq!(progress.shared.completed.0.load(Ordering::Acquire),before);
                        assert!(!progress.drained());
                    }),4);
                    assert_eq!(seen,4);
                    assert_eq!(progress.shared.completed.0.load(Ordering::Acquire),before.wrapping_add(4));
                }
                assert!(!c.has_work());assert!(progress.drained());
            }
            assert!(p.try_push(999).is_ok());
            assert_eq!(c.consume_burst(4,|x|assert_eq!(x,999)),1);
            assert!(progress.drained());
            drop(c);assert!(matches!(p.try_push(42),Err(PushError::Closed(42))));
        }
    }

    #[test]
    fn cached_cursors_preserve_wrap_full_empty_and_completion(){
        for cached in [false,true]{
            for capacity in [2,8,32,128]{
                let (mut p,mut c,progress)=channel_mode(capacity,cached);
                // Start just below usize::MAX to exercise actual cursor
                // wrap as well as physical ring wrap.
                let start=usize::MAX-3;
                let shared=&p.shared;
                shared.read.0.store(start,Ordering::Relaxed);
                shared.written.0.store(start,Ordering::Relaxed);
                shared.completed.0.store(start,Ordering::Relaxed);
                p.next=start;p.peer_read=start;c.next=start;c.peer_written=start;
                assert!(progress.drained());
                for turn in 0..64{
                    for j in 0..capacity{assert!(p.try_push(turn*capacity+j).is_ok());}
                    assert!(matches!(p.try_push(usize::MAX),Err(PushError::Full(usize::MAX))));
                    for j in 0..capacity{
                        assert!(c.consume(|x|{
                            assert_eq!(x,turn*capacity+j);
                            assert!(!progress.drained(),"completion must follow processing");
                        }));
                    }
                    assert!(!c.consume(|_|panic!("unexpected item")));
                    assert!(progress.drained());
                }
                drop(c);
                assert!(matches!(p.try_push(42),Err(PushError::Closed(42))));
            }
        }
    }

    #[test]
    fn cached_cursors_preserve_concurrent_fifo_and_completion(){
        for cached in [false,true]{
            let (mut p,mut c,progress)=channel_mode(8,cached);
            std::thread::scope(|scope|{
                scope.spawn(move||{
                    for seq in 0..20000usize{
                        let mut item=seq;
                        loop{
                            match p.try_push(item){
                                Ok(())=>break,
                                Err(PushError::Full(v))=>{item=v;std::thread::yield_now();}
                                Err(PushError::Closed(_))=>panic!("consumer closed early"),
                            }
                        }
                    }
                });
                for expected in 0..20000usize{
                    while !c.consume(|actual|assert_eq!(actual,expected)){std::thread::yield_now();}
                }
                assert!(progress.drained());
            });
        }
    }

    #[test]
    fn bounded_ring_wraparound_and_completion() {
        let (mut p,mut c,progress)=channel(8);
        for start in (0..800).step_by(8) {
            for x in start..start+8 {assert!(p.try_push(x).is_ok());}
            assert!(matches!(p.try_push(999),Err(PushError::Full(999))));
            assert!(!progress.drained());
            for x in start..start+8 {
                assert!(c.consume(|actual|assert_eq!(actual,x)));
            }
            assert!(!c.consume(|_|panic!("unexpected item")));
            assert!(progress.drained());
        }
        drop(c);
        assert!(matches!(p.try_push(1),Err(PushError::Closed(1))));
    }
}
