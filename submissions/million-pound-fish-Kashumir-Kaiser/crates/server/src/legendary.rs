//! Optional, event-driven legendary guest trials. Separate from the stable quest wire rows.
use serde::Deserialize;
use std::sync::OnceLock;
use crate::progression::Credit;

#[derive(Debug,Deserialize)]
pub struct Trial{
    pub guest:u8,pub region:u8,pub prerequisite:u8,pub rank:u8,pub skill:u8,
    pub secret:u8,pub weight:u32,pub boss:u8,pub coins:u64,pub materials:u32,pub parts:u32,
}
fn catalog()->&'static [Trial;4]{
    static DATA:OnceLock<[Trial;4]>=OnceLock::new();
    DATA.get_or_init(||{
        let d:[Trial;4]=serde_json::from_str(include_str!("../../../web/legendary-trials.json")).expect("legendary trial catalog");
        for(i,t)in d.iter().enumerate(){
            assert_eq!((t.guest,t.region,t.prerequisite,t.secret,t.boss),(i as u8+5,i as u8+1,i as u8+41,i as u8+54,i as u8+18));
            assert_eq!(crate::quest::definition(t.guest).unwrap().island,t.region);
            assert_eq!(crate::quest::giver(crate::quest::quest(t.prerequisite).unwrap()).id,t.guest);
            let s=crate::species::definition(t.secret).expect("trial secret species");
            assert!(s.secret&&s.region==t.region&&t.weight>=s.min&&t.weight<=s.max);
            assert!(crate::skills::definition(t.skill).is_some()&&t.rank>=5&&t.rank<=8);
            assert!(t.coins<=360&&t.materials<=10&&t.parts<=6);
        }
        d
    })
}
pub fn definition(guest:u8)->Option<&'static Trial>{catalog().get(guest.checked_sub(5)? as usize)}
#[derive(Clone,Copy)]
pub struct Gate{pub license:bool,pub prior:bool,pub grounds:u8,pub rank:u8,pub learned:u32}
impl Gate{
    fn permits(self,t:&Trial)->bool{
        self.license&&self.prior&&self.grounds&(1<<(t.region-1))!=0&&self.rank>=t.rank&&self.learned&(1u32<<(t.skill-1))!=0
    }
}
// State: 0 locked, 1 available, 2 hunt, 3 guardian, 4 ready, 5 claimed.
// Store only the actual progress (0 unstarted, 2..5). Eligibility is derived.
#[derive(Default,Debug)]
pub struct Book{stages:[u8;4]}
impl Book{
    pub fn state(&self,t:&Trial,g:Gate)->u8{
        let stage=self.stages[(t.guest-5) as usize];
        if stage==0{u8::from(g.permits(t))}else{stage}
    }
    pub fn titles(&self)->u8{
        self.stages.iter().enumerate().fold(0,|mask,(i,&s)|if s==5{mask|(1<<i)}else{mask})
    }
    pub fn act(&mut self,t:&Trial,g:Gate,expected:u8,claim:bool,cash:&mut u64,materials:&mut u32,parts:&mut u32)->Result<&'static str,&'static str>{
        let actual=self.state(t,g);
        if actual!=expected{return Err("Trial state changed. Refresh the guest's board.");}
        if !g.license{return Err("Earn the skiff license first.");}
        let i=(t.guest-5) as usize;
        if !claim{
            if actual!=1{return Err("This hidden trial is not available.");}
            self.stages[i]=2;return Ok("Trial accepted. Begin with the hidden-ground specimen.");
        }
        if actual!=4{return Err("Complete both trial feats before claiming.");}
        let next_cash=cash.checked_add(t.coins).ok_or("Coin balance is full.")?;
        let next_material=materials.checked_add(t.materials).ok_or("Material stock is full.")?;
        let next_parts=parts.checked_add(t.parts).ok_or("Regional part stock is full.")?;
        *cash=next_cash;*materials=next_material;*parts=next_parts;self.stages[i]=5;
        Ok("Inheritance seal earned. Your title has been recorded.")
    }
    pub fn credit(&mut self,e:Credit,skills:u32){
        // No active trial means no catalog or reward lookup on the catch path.
        if !self.stages.iter().any(|&s|s==2||s==3)||!e.won||e.role!=1||crate::progression::reward(e)==0{return;}
        // These eight exact species are disjoint between guests. No mutations,
        // family aliases, intruder wins, assisting or old catches qualify.
        let i=match e.species{54..=57=>(e.species-54) as usize,18..=21=>(e.species-18) as usize,_=>return};
        let t=&catalog()[i];
        match self.stages[i]{
            2 if e.species==t.secret&&e.weight>=t.weight=>self.stages[i]=3,
            3 if e.species==t.boss&&skills&(1u32<<(t.skill-1))!=0=>self.stages[i]=4,
            _=>{}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn gate(t:&Trial)->Gate{Gate{license:true,prior:true,grounds:1<<(t.region-1),rank:t.rank,learned:1u32<<(t.skill-1)}}
    fn e(species:u8,weight:u32)->Credit{Credit{species,weight,role:1,score:200,total:200,won:true,owner_won:true,discovery:false}}
    #[test]
    fn trials_are_hidden_ordered_and_claim_once(){
        for t in catalog(){
            let mut b=Book::default();let(mut cash,mut mats,mut parts)=(0,0,0);let g=gate(t);
            for invalid in [Gate{prior:false,..g},Gate{grounds:0,..g},Gate{rank:g.rank-1,..g},Gate{learned:0,..g},Gate{license:false,..g}]{
                assert_eq!(b.state(t,invalid),0);assert!(b.act(t,invalid,1,false,&mut cash,&mut mats,&mut parts).is_err());
            }
            let secret=e(t.secret,t.weight);let boss=e(t.boss,20000);
            b.credit(secret,0);assert_eq!(b.state(t,g),1);
            b.act(t,g,1,false,&mut cash,&mut mats,&mut parts).unwrap();
            assert!(b.act(t,g,1,false,&mut cash,&mut mats,&mut parts).is_err());
            b.credit(boss,g.learned);b.credit(Credit{weight:t.weight-1,..secret},0);
            b.credit(Credit{role:3,..secret},0);b.credit(Credit{score:10,..secret},0);
            b.credit(Credit{won:false,..secret},0);assert_eq!(b.state(t,g),2);
            b.credit(secret,0);assert_eq!(b.state(t,g),3);
            b.credit(secret,g.learned);b.credit(boss,0);b.credit(Credit{role:2,..boss},g.learned);assert_eq!(b.state(t,g),3);
            b.credit(boss,g.learned);assert_eq!(b.state(t,g),4);
            let mut full=u32::MAX;assert!(b.act(t,g,4,true,&mut cash,&mut mats,&mut full).is_err());assert_eq!((cash,mats,parts),(0,0,0));
            b.act(t,g,4,true,&mut cash,&mut mats,&mut parts).unwrap();
            assert_eq!((cash,mats,parts),(t.coins,t.materials,t.parts));assert_eq!(b.state(t,g),5);assert_eq!(b.titles(),1<<(t.region-1));
            assert!(b.act(t,g,4,true,&mut cash,&mut mats,&mut parts).is_err());
        }
        assert!(definition(4).is_none()&&definition(9).is_none());
    }
}
