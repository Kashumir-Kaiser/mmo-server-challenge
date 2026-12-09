//! Personal fishing records. Allocated lazily on the first qualifying catch or
//! invited assistance; no per-tick work, no per-catch messages, no client credit.
use serde::Deserialize;
use std::sync::OnceLock;
use crate::progression::Credit;
const COUNT:usize=crate::species::COUNT;
const REGIONS:usize=6;
const MAX_SAFE_WEIGHT:u64=9_007_199_254_740_991;
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Entry{landed:u32,best:u32,assists:u32,crew_best:u32,weight:u64}
#[derive(Debug,Deserialize)]
pub struct Collection{pub id:u8,pub required:u8,pub coins:u64,pub materials:u32}
#[derive(Deserialize)]
struct Rules{repeat_milestones:[u32;2],trophy_percent:u32,collections:[Collection;7]}
fn rules()->&'static Rules{
    static DATA:OnceLock<Rules>=OnceLock::new();
    DATA.get_or_init(||{
        let r:Rules=serde_json::from_str(include_str!("../../../web/collections.json")).expect("collection catalog");
        assert_eq!(r.repeat_milestones,[5,10]);assert_eq!(r.trophy_percent,90);
        let mut totals=[0u8;REGIONS];
        for id in 1..=COUNT as u8{totals[crate::species::definition(id).unwrap().region as usize]+=1;}
        for(i,c)in r.collections.iter().enumerate(){
            assert_eq!(c.id,i as u8);assert_eq!(c.required,if i==REGIONS{COUNT as u8}else{totals[i]});
            assert!(c.coins>0&&c.coins<=2000&&c.materials>0&&c.materials<=50);
        }
        r
    })
}
pub fn collection(id:u8)->Option<&'static Collection>{rules().collections.get(id as usize)}
#[derive(Default,Debug)]
pub struct Book{entries:Option<Box<[Entry;COUNT]>>,found:[u8;REGIONS],claimed:u8}
impl Book{
    fn entry(&self,id:u8)->Entry{
        self.entries.as_ref().and_then(|e|id.checked_sub(1).and_then(|i|e.get(i as usize))).copied().unwrap_or_default()
    }
    // Qualifying winners and invited assistants use the same verified score
    // floor as cultivation. Intruders who lose never earn an invited record.
    pub fn credit(&mut self,e:Credit)->bool{
        if crate::progression::reward(e)==0{return false;}
        if !e.won&&!(e.role==2&&e.owner_won){return false;}
        self.record(e.species,e.weight,e.won)
    }
    fn record(&mut self,id:u8,weight:u32,won:bool)->bool{
        let Some(s)=crate::species::definition(id)else{return false;};
        if weight==0||weight>1_000_000{return false;}
        let entries=self.entries.get_or_insert_with(||Box::new([Entry::default();COUNT]));
        let row=&mut entries[(id-1) as usize];
        if won{
            if row.landed==0{self.found[s.region as usize]+=1;}
            row.landed=row.landed.saturating_add(1);row.best=row.best.max(weight);
            row.weight=row.weight.saturating_add(u64::from(weight)).min(MAX_SAFE_WEIGHT);
        }else{
            row.assists=row.assists.saturating_add(1);row.crew_best=row.crew_best.max(weight);
        }
        true
    }
    pub fn counts(&self)->[u8;7]{
        let [a,b,c,d,e,f]=self.found;[a,b,c,d,e,f,a+b+c+d+e+f]
    }
    pub fn claimed(&self)->u8{self.claimed}
    pub fn claim(&mut self,id:u8,cash:&mut u64,materials:&mut u32)->Result<(),&'static str>{
        let c=collection(id).ok_or("Unknown collection.")?;
        let bit=1u8<<id;
        if self.claimed&bit!=0{return Err("Collection reward already claimed.");}
        if self.counts()[id as usize]<c.required{return Err("Complete the personal collection first.");}
        let coins=cash.checked_add(c.coins).ok_or("Coin balance is full.")?;
        let stock=materials.checked_add(c.materials).ok_or("Material stock is full.")?;
        *cash=coins;*materials=stock;self.claimed|=bit;Ok(())
    }
    // Read only the selected habitat; at most eleven rows, within one datagram
    // even with saturated counters. Exact IDs never collapse tide families.
    pub fn rows(&self,region:u8)->Vec<(u8,u32,u32,u32,u32,u64)>{
        (1..=COUNT as u8).filter(|&id|crate::species::definition(id).unwrap().region==region)
            .map(|id|{let e=self.entry(id);(id,e.landed,e.best,e.assists,e.crew_best,e.weight)}).collect()
    }
    pub fn summary(&self)->(u64,u32,u64,u32,u64){
        let Some(rows)=&self.entries else{return (0,0,0,0,0);};
        rows.iter().fold((0u64,0u32,0u64,0u32,0u64),|(n,b,a,c,w),e|(n+u64::from(e.landed),b.max(e.best),a+u64::from(e.assists),c.max(e.crew_best),w.saturating_add(e.weight).min(MAX_SAFE_WEIGHT)))
    }
    #[cfg(feature="devtools")]
    pub fn dev_everything(bag:&[(u32,u32,u8)])->Self{
        let mut b=Self::default();
        for &(weight,_,species) in bag{b.record(species,weight,true);}
        b
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn credit(id:u8,weight:u32)->Credit{Credit{species:id,weight,role:1,score:100,total:100,won:true,owner_won:true,discovery:false}}
    #[test]
    fn records_qualify_separate_crew_and_exact_species(){
        let mut b=Book::default();assert!(b.entries.is_none());
        let e=credit(54,6000);
        assert!(!b.credit(Credit{score:10,..e}));assert!(!b.credit(Credit{species:255,..e}));assert!(b.entries.is_none());
        assert!(!b.credit(Credit{role:3,won:false,score:50,total:100,..e}));
        assert!(!b.credit(Credit{role:2,won:false,owner_won:false,score:50,total:100,..e}));
        assert!(!b.credit(Credit{role:2,won:false,score:4,total:100,..e}));
        assert!(b.credit(Credit{role:2,won:false,score:50,total:100,..e}));
        assert_eq!(b.counts(),[0;7]);assert_eq!(b.entry(54).crew_best,6000);
        assert!(b.credit(e));assert!(b.credit(Credit{weight:7000,..e}));assert!(b.credit(Credit{weight:4000,..e}));
        assert_eq!(b.entry(54),Entry{landed:3,best:7000,assists:1,crew_best:6000,weight:17000});
        assert_eq!(b.counts(),[0,1,0,0,0,0,1]);
        assert!(b.credit(credit(23,1100)));assert_eq!(b.entry(6),Entry::default());
        assert_eq!(b.summary(),(4,7000,1,6000,18100));
    }
    #[test]
    fn all_collections_claim_once_atomically_and_rows_stay_bounded(){
        let mut b=Book::default();let(mut cash,mut materials)=(0,0);
        for id in 0..7{assert!(b.claim(id,&mut cash,&mut materials).is_err());}
        for id in 1..=COUNT as u8{let s=crate::species::definition(id).unwrap();assert!(b.credit(credit(id,s.max)));}
        assert_eq!(b.counts(),[4,11,11,11,11,9,57]);assert_eq!(b.claimed(),0);
        cash=u64::MAX;assert!(b.claim(0,&mut cash,&mut materials).is_err());assert_eq!(b.claimed(),0);
        cash=0;materials=u32::MAX;assert!(b.claim(0,&mut cash,&mut materials).is_err());assert_eq!((cash,b.claimed()),(0,0));
        materials=0;
        for id in 0..7{b.claim(id,&mut cash,&mut materials).unwrap();assert!(b.claim(id,&mut cash,&mut materials).is_err());}
        assert_eq!((cash,materials,b.claimed()),(4700,135,127));
        assert!(b.claim(255,&mut cash,&mut materials).is_err());
        let entries=b.entries.as_mut().unwrap();entries.fill(Entry{landed:u32::MAX,best:1_000_000,assists:u32::MAX,crew_best:1_000_000,weight:MAX_SAFE_WEIGHT});
        for region in 0..6{
            let rows=b.rows(region);assert!(rows.len()<=11);
            let payload=serde_json::json!({"type":"atlas_records","request":u32::MAX,"region":region,"rows":rows,"counts":b.counts(),"claimed":b.claimed(),"summary":b.summary()});
            assert!(serde_json::to_vec(&payload).unwrap().len()<1000);
        }
        assert_eq!(b.summary().4,MAX_SAFE_WEIGHT);
    }
}
