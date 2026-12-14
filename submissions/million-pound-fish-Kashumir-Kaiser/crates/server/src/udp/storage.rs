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
    pub(crate) fn grow(&mut self,n:usize)->bool{
        if n==0{return true}
        let limit=LIMIT_BYTES.load(Ordering::Acquire);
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

// Run outside all worker loops. Do not grant back observed high-water
// headroom when the allocator retains pages after a wave.
pub(crate) fn refresh_storage(tick:u32){
    if tick%20!=0&&tick>1{return}
    #[cfg(target_os="linux")]
    if let Some(rss)=proc_kib("/proc/self/status","VmRSS:"){
        let live=LIVE_BYTES.load(Ordering::Acquire);
        let outside=rss.saturating_sub(live);
        let high=OUTSIDE_PEAK.fetch_max(outside,Ordering::AcqRel).max(outside);
        let mut host=16usize.saturating_mul(GIB);
        if let Some(mem)=proc_kib("/proc/meminfo","MemTotal:"){host=host.min(mem);}
        if let Ok(raw)=std::fs::read_to_string("/sys/fs/cgroup/memory.max"){
            if let Ok(n)=raw.trim().parse::<usize>(){host=host.min(n);}
        }
        let guard=host/8;
        let available=proc_kib("/proc/meminfo","MemAvailable:").unwrap_or(host);
        let allowance=host.saturating_sub(high).saturating_sub(guard)
            .min(live.saturating_add(available.saturating_sub(guard)));
        LIMIT_BYTES.store(allowance,Ordering::Release);
        if tick%600==0||tick==1{
            eprintln!("udp_storage tick={tick} rss={rss} rss_peak={:?} outside_peak={high} guard={guard} limit={allowance} live={live} peak={} denied={}",
                proc_kib("/proc/self/status","VmHWM:"),PEAK_BYTES.load(Ordering::Relaxed),STORAGE_REJECTS.load(Ordering::Relaxed));
        }
    }
}

// One lease per broadcast allocation, even when every session references it.
struct SharedFrame{data:Vec<u8>,_lease:Lease}
#[derive(Default)]
pub(crate) struct Broadcast{frames:Vec<Arc<SharedFrame>>,failed:bool,_table:Lease}
pub(crate) fn chunk_broadcast(bytes:&[u8])->Broadcast{
    let mut out=Broadcast::default();
    if bytes.is_empty(){return out}
    let mut count=0;
    split_frames(bytes,|_|count+=1);
    if !out._table.grow(count*std::mem::size_of::<Arc<SharedFrame>>())||
        out.frames.try_reserve_exact(count).is_err(){out.failed=true;return out}
    split_frames(bytes,|c|{
        if out.failed{return}
        let mut lease=Lease::default();
        let mut data=Vec::new();
        if !lease.grow(c.len()+64)||data.try_reserve_exact(c.len()).is_err(){
            out.failed=true;return
        }
        data.extend_from_slice(c);
        out.frames.push(Arc::new(SharedFrame{data,_lease:lease}));
    });
    out
}

// Each slab belongs to one contiguous sequence range. Its first slice
// incurs the charge and the last slice to leave the FIFO returns it.
impl Body{
    fn private_bytes(&self,previous:Option<&Self>,retiring:bool)->usize{
        match self{
            Self::Own(b)=>b.capacity(),
            Self::Inline{..}|Self::Shared(_)=>0,
            Self::Slice{data,..}=>{
                if (retiring&&Arc::strong_count(data)>1)||
                    matches!(previous,Some(Self::Slice{data:other,..}) if Arc::ptr_eq(data,other)){0}
                else{data.len()+16}
            }
            Self::VecSlice{data,..}=>{
                if (retiring&&Arc::strong_count(data)>1)||
                    matches!(previous,Some(Self::VecSlice{data:other,..}) if Arc::ptr_eq(data,other)){0}
                else{data.capacity()+40}
            }
        }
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
    options:&UdpTuning)->Option<(Vec<Body>,usize,Lease)>{
    if vis.failed||bcast.failed{return None}
    if events.is_empty()&&bcast.frames.is_empty()&&rel.is_empty(){
        let n=vis.bodies.len();
        return Some((vis.bodies,n,vis.storage))
    }
    let mut count=vis.bodies.len()+bcast.frames.len();
    for buf in [events.as_slice(),rel]{
        if buf.len()>HARD_LIMIT{return None}
        if !buf.is_empty(){split_frames(buf,|_|count+=1);}
    }
    if count==0{return Some((Vec::new(),0,vis.storage))}
    let extra=if events.is_empty(){0}else{events.capacity().max(events.len())+64};
    let room=extra+rel.len()+64+count*std::mem::size_of::<Body>();
    if !vis.storage.grow(room){return None}
    let mut parts=Vec::new();
    parts.try_reserve_exact(count).ok()?;
    event_chunks(events,options.rel_body,options.event_move,|b|parts.push(b));
    parts.append(&mut vis.bodies);
    let event_count=parts.len();
    parts.extend(bcast.frames.iter().cloned().map(Body::Shared));
    body_chunks(rel,options.rel_body,|b|parts.push(b));
    Some((parts,event_count,vis.storage))
}

impl Session{
    fn overload(&self,stats:&NetStats){
        EXHAUSTED.fetch_add(1,Ordering::Relaxed);
        stats.slow_kicks.fetch_add(1,Ordering::Relaxed);
        self.request_kill();
    }
}

#[cfg(test)]
mod storage_tests{
    use super::*;
    use tide::proto::{S_INFO,S_LEAVE};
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
        let (mut parts,count,mut budget)=prepare_parts(&mut Vec::new(),v,&Broadcast::default(),&[],&tuning()).unwrap();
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
    fn shared_frame_has_one_owner_charge_until_last_session_drop(){
        let bytes=[1,0,S_LEAVE];
        let shared=chunk_broadcast(&bytes);
        let weak=Arc::downgrade(&shared.frames[0]);
        let mut sessions=Vec::new();
        for _ in 0..16{
            let mut st=SessState{next_seq:1,submitted_next:1,..Default::default()};
            let (mut parts,n,mut lease)=prepare_parts(&mut Vec::new(),Visibility::default(),&shared,&[],&tuning()).unwrap();
            assert!(st.commit_parts(&mut parts,n,1,&mut lease));
            assert_eq!(st.backing.0,0);
            sessions.push(st);
        }
        drop(shared);assert_eq!(weak.strong_count(),16);
        sessions.truncate(1);assert_eq!(weak.strong_count(),1);
        drop(sessions);assert!(weak.upgrade().is_none());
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
