//! Exact worker-local STATE frame and complete packet-body plan reuse.
//! The client-specific DATA headers and TICK_END are never cached. Cache
//! keys are canonical ordered snapshot row spans, not approximate
//! visibility signatures. Collisions, over-budget and cold paths fall back.
use super::*;

const BLOCK_SLOTS:usize=1024;
const PLAN_SLOTS:usize=128;
const MAX_NEW_BLOCKS:usize=2048;
const MAX_NEW_PLANS:usize=256;
// Per worker and publication. Queued plans own their private blocks.
const MAX_PRIVATE_BLOCKS: usize = 128;
#[derive(Debug)]
struct PartialScatter(bool);
impl Default for PartialScatter {
    fn default() -> Self {
        Self(std::env::var("TIDE_TX_PARTIAL_SCATTER").as_deref() == Ok("1")
            && Mode::configured() == Mode::Scatter)
    }
}

const MAX_SPANS:usize=24;
const BODY_CAP:usize=DGRAM_MAX-DATA_HDR;
const MAX_REPEAT_RUNS:usize=128;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(in crate::udp) enum Mode{Off,Copy,Scatter}
impl Mode{
    pub(in crate::udp) fn configured()->Self{
        match std::env::var("TIDE_TX_SHARED_STATE").as_deref().unwrap_or("off"){
            "off"=>Self::Off,"copy"=>Self::Copy,"scatter"=>Self::Scatter,
            v=>panic!("unknown TIDE_TX_SHARED_STATE={v}; use off, copy or scatter"),
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum ReuseMode{Off,Repeat,Persistent}
impl Default for ReuseMode{
    fn default()->Self{
        match std::env::var("TIDE_TX_SHARED_REUSE").as_deref().unwrap_or("off"){
            "off"=>Self::Off,"repeat"=>Self::Repeat,"persistent"=>Self::Persistent,
            v=>panic!("unknown TIDE_TX_SHARED_REUSE={v}; use off, repeat or persistent"),
        }
    }
}

#[derive(Clone,Copy,Default,Eq)]
struct BlockKey{
    spans:[(u32,u32);MAX_SPANS],
    used:usize,
    count:usize,
    hash:u64,
}
impl PartialEq for BlockKey {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.count == other.count && self.used == other.used
            && self.spans[..self.used] == other.spans[..other.used]
    }
}
impl BlockKey{
    #[inline]
    fn push(&mut self,start:usize,len:usize)->Option<()>{
        let a=u32::try_from(start).ok()?;
        let b=u32::try_from(start.checked_add(len)?).ok()?;
        if self.used!=0&&self.spans[self.used-1].1==a{
            self.spans[self.used-1].1=b;
        }else{
            if self.used==MAX_SPANS{return None;}
            self.spans[self.used]=(a,b);self.used+=1;
        }
        self.count+=len;
        Some(())
    }
    #[inline]
    fn finish(&mut self){
        let mut h=self.count as u64;
        for &(a,b) in &self.spans[..self.used]{
            h=(h^((u64::from(a)<<32)|u64::from(b))).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            h^=h>>29;
        }
        self.hash=h;
    }
    #[inline]
    fn slot(&self)->usize{self.hash as usize&(BLOCK_SLOTS-1)}
    fn header(&self,tick:u32)->[u8;STATE_HEADER]{
        let mut h=[0;STATE_HEADER];
        h[..2].copy_from_slice(&((7+RECORD*self.count) as u16).to_le_bytes());
        h[2]=tide::proto::S_STATE;
        h[3..7].copy_from_slice(&tick.to_le_bytes());
        h[7..9].copy_from_slice(&(self.count as u16).to_le_bytes());
        h
    }
    fn parts<'a>(&self,records:&'a [[u8;RECORD]],mut emit:impl FnMut(&'a[u8])){
        for &(a,b) in &self.spans[..self.used]{
            emit(records[a as usize..b as usize].as_flattened());
        }
    }
}

// The 1400-byte GSO segmentation is unchanged: every full body is
// padded with zeroes, while a final segment uses only its frame length.
struct FrameBlock{bytes:[u8;BODY_CAP],len:usize}
impl FrameBlock{
    fn new(key:&BlockKey,records:&[[u8;RECORD]],tick:u32)->Self{
        let mut block=Self{bytes:[0;BODY_CAP],len:STATE_HEADER};
        block.bytes[..STATE_HEADER].copy_from_slice(&key.header(tick));
        key.parts(records,|part|{
            let end=block.len+part.len();
            block.bytes[block.len..end].copy_from_slice(part);
            block.len=end;
        });
        debug_assert_eq!(block.len,STATE_HEADER+key.count*RECORD);
        block
    }

    // A cached block's header may refer to a previous tick. Validate
    // ONLY the record bytes, once per exact block key per publication.
    // No collision-prone signature is sufficient for a cache hit.
    fn payload_matches(&self,key:&BlockKey,records:&[[u8;RECORD]])->bool{
        if self.len!=STATE_HEADER+RECORD*key.count{return false;}
        let mut at=STATE_HEADER;
        for &(start, stop) in &key.spans[..key.used] {
            let part = records[start as usize..stop as usize].as_flattened();
            let end = at + part.len();
            if &self.bytes[at..end] != part { return false; }
            at = end;
        }
        at == self.len
    }
}
struct Entry{key:BlockKey,body:Option<Arc<FrameBlock>>,checked:u64}

// Complete packet-body plans are immutable across asynchronous sender
// lifetimes. Multiple plans may point to the same exact frame block.
pub(in crate::udp) struct SharedBody{blocks:Vec<Arc<FrameBlock>>,fresh_headers:bool}
impl SharedBody{
    pub(super) fn fresh_headers(&self)->bool{self.fresh_headers}
    pub(super) fn parts<'a>(&'a self,headers:&'a Plan,tail:&'a[u8],mut emit:impl FnMut(&'a[u8])){
        for i in 0..headers.segs{
            let block=self.blocks.get(i);
            if self.fresh_headers&&block.is_some(){
                // Current combined DATA/STATE header replaces the old
                // cached STATE header without adding another iovec.
                emit(&headers.headers[i][..DATA_HDR+STATE_HEADER]);
            }else{emit(&headers.headers[i][..DATA_HDR]);}
            if let Some(block)=block{
                let start=if self.fresh_headers{STATE_HEADER}else{0};
                let end=if i+1==headers.segs{block.len}else{BODY_CAP};
                emit(&block.bytes[start..end]);
            }
            if i+1==headers.segs{emit(tail);}
        }
    }
}
struct PlanEntry{hash:u64,body:Arc<SharedBody>}

#[derive(Default)]
pub(in crate::udp) struct Cache{
    stamp:Option<(u32,usize,usize)>,
    entries:Vec<Option<Entry>>,
    plans:Vec<Option<PlanEntry>>,
    keys:Vec<BlockKey>,
    new_blocks:usize,
    new_plans:usize,
    partial: PartialScatter,
    private_blocks: usize,
    reuse:ReuseMode,
    epoch:u64,
    last_runs:Vec<Range<usize>>,
    last_count:Option<usize>,
    last_plan:Option<Arc<SharedBody>>,
    #[cfg(test)]
    repeated:usize,
    #[cfg(test)]
    persistent_hits:usize,
}
impl Cache{
    fn clear_repeat(&mut self){
        self.last_count=None;self.last_runs.clear();self.last_plan=None;
    }
    // Only the producer can mutate this bank. Outstanding plans have
    // their own Arcs, so clearing a tick cannot invalidate queued data.
    pub(in crate::udp) fn end_tick(&mut self){
        if self.stamp.take().is_none(){return;}
        if self.reuse!=ReuseMode::Persistent{
            for entry in &mut self.entries{*entry=None;}
            for plan in &mut self.plans{*plan=None;}
        }
        self.clear_repeat();
        self.private_blocks=0;
        self.keys.clear();self.new_blocks=0;self.new_plans=0;
    }
    fn begin(&mut self,tick:u32,records:&[[u8;RECORD]]){
        let stamp=(tick,records.as_ptr() as usize,records.len());
        if self.stamp==Some(stamp){return;}
        self.end_tick();
        self.stamp=Some(stamp);
        if self.reuse==ReuseMode::Persistent{
            self.epoch=self.epoch.checked_add(1).expect("shared payload epoch exhausted");
        }
        self.entries.resize_with(BLOCK_SLOTS,||None);
        self.plans.resize_with(PLAN_SLOTS,||None);
    }
    // Split the exact ordered record stream at the reference packet
    // boundaries. Coalesce adjacent pieces, including empty-run gaps.
    // A single excessively fragmented block falls back without encoding.
    fn make_keys(&mut self,records_len:usize,runs:&[Range<usize>],mut count:usize)->Option<()>{
        self.keys.clear();
        let mut spans=runs.iter().filter(|r|!r.is_empty());
        let mut run=spans.next().cloned();
        while count!=0{
            let n=count.min(FIT);
            let mut key=BlockKey::default();
            let mut left=n;
            while left!=0{
                let r=run.as_mut()?;
                if r.end>records_len||r.start>=r.end{return None;}
                let k=left.min(r.len());
                key.push(r.start,k)?;
                r.start+=k;left-=k;
                if std::ops::Range::is_empty(r){run=spans.next().cloned();}
            }
            key.finish();self.keys.push(key);count-=n;
        }
        if run.is_some()||spans.next().is_some(){return None;}
        Some(())
    }
    #[inline]
    fn find(&self,key:&BlockKey)->Option<&Arc<FrameBlock>>{
        let entry=self.entries[key.slot()].as_ref()?;
        if &entry.key!=key||
            (self.reuse==ReuseMode::Persistent&&entry.checked!=self.epoch){return None;}
        entry.body.as_ref()
    }
    fn observe(&mut self,key:BlockKey,records:&[[u8;RECORD]],tick:u32){
        let slot=&mut self.entries[key.slot()];
        if let Some(entry)=slot.as_mut(){
            if entry.key==key{
                if self.reuse==ReuseMode::Persistent&&entry.checked!=self.epoch{
                    if let Some(body)=&entry.body{
                        if !body.payload_matches(&key,records){
                            // Outstanding plans own the old block; never
                            // rewrite it, even if a new tick uses this key.
                            entry.body=None;
                        }else{
                            #[cfg(test)]
                            {self.persistent_hits+=1;}
                        }
                    }
                    entry.checked=self.epoch;
                }
                // Two-hit admission: do not copy cold one-off blocks
                // merely to populate the cache.
                if entry.body.is_none()&&self.new_blocks<MAX_NEW_BLOCKS{
                    entry.body=Some(Arc::new(FrameBlock::new(&key,records,tick)));
                    self.new_blocks+=1;
                }
                return;
            }
        }
        *slot=Some(Entry{key,body:None,checked:self.epoch});
    }
    pub(in crate::udp) fn prepare(&mut self,records:&[[u8;RECORD]],runs:&[Range<usize>],
                                  tick:u32,count:usize)->bool{
        self.begin(tick,records);
        if self.reuse!=ReuseMode::Off{
            // Adjacent viewers frequently share the complete ordered
            // visibility stream. Reuse only after exact run equality
            // and a successful preparation in this same publication.
            if self.last_count==Some(count)&&self.last_runs.as_slice()==runs{
                #[cfg(test)]
                {self.repeated+=1;}
                return true;
            }
            self.clear_repeat();
        }
        self.last_plan = None;
        if self.make_keys(records.len(),runs,count).is_none(){return false;}
        for i in 0..self.keys.len(){
            let key=self.keys[i];self.observe(key,records,tick);
        }
        // Recheck exact keys after observation: another frame of the
        // same view might have evicted a colliding direct-map slot.
        let hits=self.keys.iter().filter(|k|self.find(k).is_some()).count();
        let ready=hits!=0&&hits*2>=self.keys.len();
        if ready&&self.reuse!=ReuseMode::Off&&runs.len()<=MAX_REPEAT_RUNS{
            self.last_runs.extend_from_slice(runs);self.last_count=Some(count);
        }
        let missing = self.keys.len() - hits;
        if self.partial.0 && ready && missing > 0
            && missing <= MAX_PRIVATE_BLOCKS - self.private_blocks
            && self.new_plans < MAX_NEW_PLANS
        {
            let blocks = self.keys.iter().map(|key| {
                self.find(key).cloned().unwrap_or_else(|| {
                    Arc::new(FrameBlock::new(key, records, tick))
                })
            }).collect();
            self.private_blocks += missing;
            self.new_plans += 1;
            self.last_plan = Some(Arc::new(SharedBody {
                blocks,
                fresh_headers: self.reuse == ReuseMode::Persistent,
            }));
        }
        ready
    }
    pub(in crate::udp) fn sampled_blocks(&self) -> (usize,usize,usize) {
        let hits = self.keys.iter().filter(|k| self.find(k).is_some()).count();
        (hits, self.keys.len(), self.private_blocks)
    }
    // A complete plan needs no snapshot Arc, no per-client run copy and
    // only one shared ownership increment on a whole-plan hit.
    pub(in crate::udp) fn plan(&mut self)->Option<Arc<SharedBody>>{
        if let Some(body)=&self.last_plan{return Some(Arc::clone(body));}
        let mut hash=self.keys.len() as u64;
        for key in &self.keys{
            self.find(key)?;
            hash=(hash^key.hash).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            hash^=hash>>31;
        }
        let slot=hash as usize&(PLAN_SLOTS-1);
        if let Some(entry)=&self.plans[slot]{
            if entry.hash==hash&&entry.body.blocks.len()==self.keys.len()&&
                entry.body.blocks.iter().zip(&self.keys).all(|(a,k)|
                    self.find(k).is_some_and(|b|Arc::ptr_eq(a,b))){
                let body=Arc::clone(&entry.body);
                if self.last_count.is_some(){self.last_plan=Some(Arc::clone(&body));}
                return Some(body);
            }
        }
        if self.new_plans>=MAX_NEW_PLANS{return None;}
        let blocks=self.keys.iter().map(|k|Arc::clone(self.find(k).expect("resident frame"))).collect();
        let body=Arc::new(SharedBody{blocks,fresh_headers:self.reuse==ReuseMode::Persistent});
        self.new_plans+=1;
        self.plans[slot]=Some(PlanEntry{hash,body:Arc::clone(&body)});
        if self.last_count.is_some(){self.last_plan=Some(Arc::clone(&body));}
        Some(body)
    }
    // Contiguous A/B backend. A partially shared view copies its cached
    // frames as single spans, and writes uncached frames straight from
    // the authoritative rows. Never materialize a cold frame twice.
    pub(in crate::udp) fn copy_into(&self,mut buf:Vec<u8>,hdr:(u32,u32,u32,u32),layout:Layout,
                                   records:&[[u8;RECORD]],tail:&[u8])->Vec<u8>{
        let mut header=[0u8;DATA_HDR];
        let (session,ack,tick,rel_next)=hdr;
        header[0]=K_DATA;header[1..5].copy_from_slice(&session.to_le_bytes());
        header[5..9].copy_from_slice(&ack.to_le_bytes());
        header[9..13].copy_from_slice(&tick.to_le_bytes());
        header[13..17].copy_from_slice(&rel_next.to_le_bytes());
        header[NSEG_AT]=layout.segs as u8;
        buf.clear();buf.reserve(layout.total);
        for i in 0..layout.segs{
            header[17]=i as u8;buf.extend_from_slice(&header);
            if let Some(key)=self.keys.get(i){
                if let Some(block)=self.find(key){
                    let len=if i+1==layout.segs{block.len}else{BODY_CAP};
                    let start=if self.reuse==ReuseMode::Persistent{
                        buf.extend_from_slice(&key.header(tick));STATE_HEADER
                    }else{0};
                    buf.extend_from_slice(&block.bytes[start..len]);
                }else{
                    buf.extend_from_slice(&key.header(tick));
                    key.parts(records,|part|buf.extend_from_slice(part));
                }
            }
            if i+1==layout.segs{buf.extend_from_slice(tail);}
            else{buf.resize((i+1)*DGRAM_MAX,0);}
        }
        debug_assert_eq!(buf.len(),layout.total);
        buf
    }
}
