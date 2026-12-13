//! Optional whole-port pipeline. The simulation thread changes owners only
//! after a joined broadcast AND both FIFO fences. Workers publish no borrows.
use super::*;
use std::sync::mpsc::{sync_channel,Receiver,SyncSender};
const P:usize=16;
const DEPTH:usize=4;
const LIMIT:usize=256*DGRAM_MAX;
type Meta=(SendAddress,usize,usize,usize);
struct Block{port:usize,bytes:Arc<Vec<u8>>,meta:Vec<Meta>}
enum Work{Send(Block),Fence,Stop}
struct Lane{
    send:SyncSender<Work>,done:Mutex<Receiver<()>>,
    handle:Mutex<Option<std::thread::JoinHandle<()>>>,
}
struct Pool{
    lanes:Vec<Lane>,empty:Vec<Mutex<Receiver<Block>>>,
    stalled:AtomicU64,active:AtomicBool,
}
static POOL:OnceLock<Pool>=OnceLock::new();
#[repr(align(64))]
#[derive(Default)]
struct Service {offered:AtomicU64,accepted:AtomicU64,refused:AtomicU64}
static SERVICE:OnceLock<[Service;P]>=OnceLock::new();
pub(super) fn account_direct(port:usize,n:usize){
    if let Some(c)=SERVICE.get().and_then(|s|s.get(port)){
        c.offered.fetch_add(n as u64,Ordering::Relaxed);
        c.accepted.fetch_add(n as u64,Ordering::Relaxed);
    }
}
pub(super) fn account(port:usize,q:&[Out],(drops,n):(usize,usize)){
    if let Some(c)=SERVICE.get().and_then(|s|s.get(port)){
        let offered=if drops==0{n}else{q.iter().map(Out::batch_bytes).sum::<usize>().max(n)};
        c.offered.fetch_add(offered as u64,Ordering::Relaxed);
        c.accepted.fetch_add(n as u64,Ordering::Relaxed);
        if drops!=0{c.refused.fetch_add(drops as u64,Ordering::Relaxed);}
    }
}
pub(crate) fn sample()->Option<[(u64,u64,u64);P]>{
    SERVICE.get().map(|a|std::array::from_fn(|p|{
        let c=&a[p];
        (c.offered.swap(0,Ordering::Relaxed),c.accepted.swap(0,Ordering::Relaxed),c.refused.swap(0,Ordering::Relaxed))
    }))
}
pub(crate) fn init(stats:Arc<NetStats>){
    if async_senders()==0&&std::env::var("TIDE_CURRENT").as_deref()==Ok("on"){
        SERVICE.get_or_init(||std::array::from_fn(|_|Service::default()));
    }
    if async_senders()!=0||sockets().len()!=P||std::env::var("TIDE_PORT_PIPELINE").as_deref()!=Ok("on"){return}
    POOL.get_or_init(||{
        let mut empty=Vec::new();
        let mut returns=Vec::new();
        for port in 0..P{
            let (tx,rx)=sync_channel(DEPTH);
            for _ in 0..DEPTH{
                let mut bytes=vec![0u8;LIMIT];bytes.clear();
                tx.send(Block{port,bytes:Arc::new(bytes),meta:Vec::with_capacity(256)}).unwrap();
            }
            empty.push(Mutex::new(rx));returns.push(tx);
        }
        let mut lanes=Vec::new();
        for lane in 0..2{
            let recycle=returns.clone();
            let stats=stats.clone();
            let (send,rx)=sync_channel(P*DEPTH/2);
            let (ack,done)=sync_channel(1);
            let handle=std::thread::Builder::new().name(format!("port-output-{lane}")).spawn(move||{
                let mut q=Vec::with_capacity(256);
                while let Ok(item)=rx.recv(){
                    match item{
                        Work::Stop=>break,
                        Work::Fence=>{if ack.send(()).is_err(){break}},
                        Work::Send(mut block)=>{
                            let port=block.port;
                            for (addr,start,end,segs) in block.meta.drain(..){
                                q.push(Out::new(port,addr,PacketBuf::Shared{bytes:block.bytes.clone(),range:start..end},segs));
                            }
                            let (dropped,bytes)=send_batch(&sockets()[port],&q);
                            account(port,&q,(dropped,bytes));
                            stats.bytes_out.fetch_add(bytes as u64,Ordering::Relaxed);
                            if dropped!=0{stats.tx_drops.fetch_add(dropped as u64,Ordering::Relaxed);}
                            q.clear();
                            Arc::get_mut(&mut block.bytes).expect("completed payload").clear();
                            if recycle[port].send(block).is_err(){break}
                        }
                    }
                }
            }).expect("start bounded port writer");
            lanes.push(Lane{send,done:Mutex::new(done),handle:Mutex::new(Some(handle))});
        }
        Pool{lanes,empty,stalled:AtomicU64::new(0),active:AtomicBool::new(false)}
    });
}
pub(crate) fn begin(request:bool)->bool{
    let Some(pool)=POOL.get()else{return false};
    pool.active.store(request,Ordering::Release);request
}
pub(crate) fn active()->bool{POOL.get().is_some_and(|p|p.active.load(Ordering::Acquire))}
pub(crate) fn drain()->u64{
    let Some(pool)=POOL.get()else{return 0};
    if !pool.active.swap(false,Ordering::AcqRel){return 0}
    for l in &pool.lanes{l.send.send(Work::Fence).expect("port writer unavailable");}
    for l in &pool.lanes{l.done.lock().unwrap().recv().expect("output fence");}
    pool.stalled.swap(0,Ordering::Relaxed)
}
pub(crate) fn stop(){
    if let Some(pool)=POOL.get(){
        drain();
        for l in &pool.lanes{
            let _=l.send.send(Work::Stop);
            if let Some(handle)=l.handle.lock().unwrap().take(){handle.join().expect("port writer");}
        }
    }
}
pub(super) fn submit(port:usize,q:&[Out],sources:&scatter::InlineSources){
    let pool=POOL.get().unwrap();
    let out=&pool.lanes[port%2].send;
    let available=pool.empty[port].lock().unwrap();
    let acquire=||available.try_recv().unwrap_or_else(|_|{
        let start=Instant::now();
        // A failed sender must never leave the producer waiting forever.
        loop{
            match available.recv_timeout(Duration::from_millis(5)){
                Ok(b)=>{pool.stalled.fetch_add(start.elapsed().as_micros() as u64,Ordering::Relaxed);return b},
                Err(_)=>assert!(!pool.lanes[port%2].handle.lock().unwrap().as_ref().unwrap().is_finished(),"port output stopped"),
            }
        }
    });
    let mut b=acquire();
    for o in q{
        let n=o.segment_count();
        assert!((1..=255).contains(&n));
        let widened=match &o.buf{
            PacketBuf::OwnStride{bytes,stride}=>Some(expand_gso_stride(bytes.clone(),n,*stride)),
            _=>o.buf.materialize_scatter(Some(sources),n),
        };
        let bytes=widened.as_deref().unwrap_or_else(||o.buf.bytes());
        assert!(bytes.len()<=LIMIT);
        if b.bytes.len()+bytes.len()>LIMIT||b.meta.len()==256{
            out.send(Work::Send(b)).expect("publish port block");b=acquire();
        }
        let start=b.bytes.len();
        Arc::get_mut(&mut b.bytes).unwrap().extend_from_slice(bytes);
        b.meta.push((o.addr,start,b.bytes.len(),n));
    }
    out.send(Work::Send(b)).expect("publish final port block");
}
