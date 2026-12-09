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

pub struct Producer<T> { shared:Arc<Shared<T>> }
pub struct Consumer<T> { shared:Arc<Shared<T>> }
// A progress handle has no slot access.
pub struct Progress<T> { shared:Arc<Shared<T>> }
pub enum PushError<T> { Full(T), Closed(T) }

pub fn channel<T:Send>(capacity:usize)->(Producer<T>,Consumer<T>,Progress<T>) {
    assert!(capacity.is_power_of_two()&&(2..=1024).contains(&capacity));
    let shared=Arc::new(Shared{
        read:Cursor(AtomicUsize::new(0)),written:Cursor(AtomicUsize::new(0)),
        completed:Cursor(AtomicUsize::new(0)),closed:AtomicBool::new(false),
        mask:capacity-1,slots:(0..capacity).map(|_|UnsafeCell::new(MaybeUninit::uninit())).collect(),
    });
    (Producer{shared:shared.clone()},Consumer{shared:shared.clone()},Progress{shared})
}
impl<T> Producer<T> {
    pub fn try_push(&mut self,item:T)->Result<(),PushError<T>> {
        let s=&self.shared;
        if s.closed.load(Ordering::Acquire){return Err(PushError::Closed(item));}
        let w=s.written.0.load(Ordering::Relaxed);
        let r=s.read.0.load(Ordering::Acquire);
        if w.wrapping_sub(r)>s.mask{return Err(PushError::Full(item));}
        // SAFETY: ring not full; consumer released this slot before reuse.
        unsafe {(*s.slots[w&s.mask].get()).write(item);}
        s.written.0.store(w.wrapping_add(1),Ordering::Release);
        Ok(())
    }
}
impl<T> Consumer<T> {
    pub fn consume(&mut self,process:impl FnOnce(T))->bool {
        let s=&self.shared;
        let r=s.read.0.load(Ordering::Relaxed);
        if r==s.written.0.load(Ordering::Acquire){return false;}
        // SAFETY: producer published this initialized slot; unique reader.
        let item=unsafe {(*s.slots[r&s.mask].get()).assume_init_read()};
        let next=r.wrapping_add(1);
        s.read.0.store(next,Ordering::Release);
        // Mark completed only after send/recycle. A panic still leaves
        // the slot correctly consumed and Drop marks the receiver closed.
        process(item);
        s.completed.0.store(next,Ordering::Release);
        true
    }
}
impl<T> Drop for Consumer<T> {
    fn drop(&mut self){self.shared.closed.store(true,Ordering::Release);}
}
impl<T> Progress<T> {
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
