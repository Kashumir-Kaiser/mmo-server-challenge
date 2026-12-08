//! Optional, round-driven fishing combat. Starter/common encounters retain
//! their original checks. All resources live on the active encounter only.
use serde::{Deserialize,Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize,Default)]
#[serde(rename_all="snake_case")]
pub enum Tactic { #[default] Reel, Brace, Release }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Profile { pub intensity:u8 }
impl Profile {
    pub fn for_species(species:u8)->Option<Self>{
        let intensity=match species{
            6|9|12|15=>1,
            7|10|13|16=>2,
            18..=21=>3,
            17=>4,
            _=>return None,
        };
        Some(Self{intensity})
    }
}
#[derive(Clone,Copy,Debug,Serialize)]
pub struct Line {
    pub tension:u8,
    pub endurance:u8,
    pub endurance_max:u8,
    pub tactic:Tactic,
    pub chosen:bool,
    pub last_overload:bool,
    pub last_exhausted:bool,
}
impl Line {
    pub fn new(endurance_points:u8)->Self{
        let max=100+endurance_points.min(8)*5;
        Self{tension:20,endurance:max,endurance_max:max,tactic:Tactic::Reel,chosen:false,last_overload:false,last_exhausted:false}
    }
    pub fn select(&mut self,tactic:Tactic)->bool{
        if self.chosen{return false;}
        self.tactic=tactic;self.chosen=true;true
    }
    pub fn next_round(&mut self){self.tactic=Tactic::Reel;self.chosen=false;}
    pub fn productive(&self)->bool{self.tactic!=Tactic::Release}
    pub fn settle(&mut self,profile:Profile,quality:u16,pulls:u32)->Resolution{
        let mut r=Resolution{pulls:0,score_pct:0,damage:0};
        self.last_overload=false;self.last_exhausted=false;
        if quality==0{
            self.tension=self.tension.saturating_add(12+profile.intensity*4);
            self.endurance=self.endurance.saturating_sub(4);
        }else{
            match self.tactic{
                Tactic::Reel=>{
                    let cost=6+profile.intensity;
                    let exhausted=self.endurance<cost;
                    self.endurance=self.endurance.saturating_sub(cost);
                    self.tension=self.tension.saturating_add(profile.intensity*2+if quality<110{12}else{0});
                    self.last_exhausted=exhausted;
                    r.pulls=if exhausted{pulls.min(1)}else{pulls};
                    r.score_pct=if exhausted{50}else{100};
                }
                Tactic::Brace=>{
                    self.tension=self.tension.saturating_sub(12);
                    self.endurance=self.endurance.saturating_add(4).min(self.endurance_max);
                    r.pulls=pulls.div_ceil(2);r.score_pct=50;
                }
                Tactic::Release=>{
                    self.tension=self.tension.saturating_sub(35);
                    self.endurance=self.endurance.saturating_add(30).min(self.endurance_max);
                }
            }
        }
        // Pressure is independent of missed-check damage. A guard does not
        // protect against an overloaded line, even on a successful check.
        if self.tension>=100{self.tension=60;r.damage=1;self.last_overload=true;}
        r
    }
}
#[derive(Debug,PartialEq,Eq)]
pub struct Resolution{pub pulls:u32,pub score_pct:u32,pub damage:u8}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn resources_are_bounded_and_tactics_require_verified_hits(){
        let p=Profile::for_species(17).unwrap();let mut l=Line::new(8);
        assert_eq!(l.endurance,140);assert!(Profile::for_species(1).is_none());
        assert!(l.select(Tactic::Reel));assert!(!l.select(Tactic::Release));
        assert_eq!(l.settle(p,150,5),Resolution{pulls:5,score_pct:100,damage:0});
        assert_eq!((l.tension,l.endurance),(28,130));
        l.next_round();assert!(l.select(Tactic::Brace));
        assert_eq!(l.settle(p,100,5),Resolution{pulls:3,score_pct:50,damage:0});
        assert_eq!((l.tension,l.endurance),(16,134));
        l.next_round();l.select(Tactic::Release);
        assert_eq!(l.settle(p,150,5),Resolution{pulls:0,score_pct:0,damage:0});
        assert_eq!((l.tension,l.endurance),(0,140));
        l.next_round();l.select(Tactic::Release);
        assert_eq!(l.settle(p,0,5),Resolution{pulls:0,score_pct:0,damage:0});
        assert_eq!((l.tension,l.endurance),(28,136));
    }
    #[test]
    fn overload_and_exhaustion_do_not_disappear_after_a_hit(){
        let p=Profile::for_species(17).unwrap();let mut l=Line::new(0);
        l.tension=95;l.endurance=2;
        assert_eq!(l.settle(p,150,8),Resolution{pulls:1,score_pct:50,damage:1});
        assert!(l.last_overload&&l.last_exhausted);assert_eq!((l.tension,l.endurance),(60,0));
        l.next_round();assert_eq!(l.tactic,Tactic::Reel);assert!(!l.chosen);
        l.select(Tactic::Release);l.settle(p,150,8);
        assert_eq!((l.tension,l.endurance),(25,30));assert!(!l.last_overload&&!l.last_exhausted);
    }
    #[test]
    fn prudent_solo_play_can_finish_leviathan_with_starter_upgraded_rod(){
        let p=Profile::for_species(17).unwrap();let mut line=Line::new(0);
        let mut rounds=0;let mut damage=0;
        for phase in [24u32,32,40]{
            let mut stamina=phase;
            while stamina>0{
                rounds+=1;assert!(rounds<200);
                line.next_round();
                if line.endurance<20||line.tension>=70{line.select(Tactic::Release);}
                let r=line.settle(p,120,2);
                stamina=stamina.saturating_sub(r.pulls);damage+=r.damage;
            }
        }
        assert_eq!(damage,0);assert!(rounds>48);
    }
}
