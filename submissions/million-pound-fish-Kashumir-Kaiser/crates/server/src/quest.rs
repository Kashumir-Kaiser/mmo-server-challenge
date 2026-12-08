//! Small, event-driven school quest book. Only commands and completed catches
//! touch progress; movement, visibility, and the 20 Hz simulation do not.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all="snake_case")]
enum Objective { HeavyCatch, CleanCatch, CrewOrSolo }

#[derive(Debug, Deserialize)]
pub struct Quest {
    kind: Objective,
    pub goal:u8,
    weight:u32,
    pub coins:u64,
    pub materials:u32,
}

#[derive(Debug, Deserialize)]
pub struct Master {
    pub id:u8,
    pub island:u8,
    stand:[i32;2],
    pub quest:Quest,
}

fn masters()->&'static [Master;4] {
    static MASTERS:OnceLock<[Master;4]>=OnceLock::new();
    MASTERS.get_or_init(||{
        let m:[Master;4]=serde_json::from_str(include_str!("../../../web/masters.json")).expect("master quest definitions");
        for (i,def) in m.iter().enumerate() {
            assert_eq!(def.id as usize,i+1);
            assert!(def.quest.goal>0);
            assert!(crate::harbor::islands().iter().any(|island|island.id==def.island));
        }
        m
    })
}
pub fn definition(id:u8)->Option<&'static Master>{
    id.checked_sub(1).and_then(|i|masters().get(i as usize))
}
pub fn position(m:&Master)->(f32,f32){
    let i=crate::harbor::islands().iter().find(|i|i.id==m.island).expect("master island");
    (((i.cx+m.stand[0]) as f32+0.5)*25.,((i.cy+m.stand[1]) as f32+0.5)*25.)
}
pub fn near(m:&Master,x:f32,y:f32,layer:u8)->bool{
    let (px,py)=position(m);
    layer==3&&(x-px).hypot(y-py)<=44.
}
// On-foot catches must occur on a central pier. A skiff can also fish the
// waters within 900 units of an island center. Regions never overlap.
// Starter fish and the northwest diving encounter cannot count.
pub fn region(x:f32,y:f32,layer:u8)->Option<u8>{
    if layer!=1&&layer!=3{return None;}
    if layer==3&&!crate::harbor::central_pier(x,y){return None;}
    crate::harbor::islands().iter().find(|i|{
        let cx=(i.cx as f32+0.5)*25.;let cy=(i.cy as f32+0.5)*25.;
        let dx=x-cx;let dy=y-cy;dx*dx+dy*dy<=900.*900.
    }).map(|i|i.id)
}

#[derive(Default,Clone,Copy,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="snake_case")]
pub enum State { #[default] Available, Active, Ready, Complete }

#[derive(Default,Clone,Copy,Debug,PartialEq,Eq,Serialize)]
pub struct Progress { pub state:State, pub count:u8 }

#[derive(Default,Serialize)]
#[serde(transparent)]
pub struct Book([Progress;4]);

#[derive(Clone,Copy)]
pub struct CatchEvent {
    pub won:bool,
    pub weight:u32,
    pub breaks:u8,
    pub role:u8,
    pub score:u32,
    pub total:u64,
}
impl Book {
    pub fn interact(&mut self,m:&Master,turn_in:bool)->Result<Option<(u64,u32)>, &'static str>{
        let p=&mut self.0[(m.id-1) as usize];
        match (p.state,turn_in){
            (State::Available,false)=>{p.state=State::Active;Ok(None)}
            (State::Ready,true)=>{p.state=State::Complete;Ok(Some((m.quest.coins,m.quest.materials)))}
            (State::Available,true)=>Err("Accept the training quest first."),
            (State::Active,_)=>Err("Finish your training objective first."),
            (State::Ready,false)=>Err("Report your success to claim the reward."),
            (State::Complete,_)=>Err("This training reward has already been claimed."),
        }
    }
    pub fn credit(&mut self,island:u8,event:CatchEvent){
        // Four fixed slots; only a completed fishing encounter invokes this.
        for m in masters().iter().filter(|m|m.island==island){
            let p=&mut self.0[(m.id-1) as usize];
            if p.state!=State::Active{continue;}
            let q=&m.quest;
            let amount=match q.kind{
                Objective::HeavyCatch if event.won&&event.weight>=q.weight=>1,
                Objective::CleanCatch if event.won&&event.breaks==0=>1,
                Objective::CrewOrSolo if event.role==2&&event.score>0&&event.score as u64*20>=event.total=>q.goal,
                Objective::CrewOrSolo if event.won=>1,
                _=>0,
            };
            p.count=p.count.saturating_add(amount).min(q.goal);
            if p.count>=q.goal{p.state=State::Ready;}
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn event()->CatchEvent{CatchEvent{won:true,weight:400,breaks:0,role:1,score:100,total:100}}
    #[test]
    fn all_masters_have_valid_geometry(){
        let map=tide::map::TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        assert_eq!(masters().len(),4);
        for m in masters(){
            let (x,y)=position(m);
            assert!(map.allowed_at(x,y,3));assert!(!map.allowed_at(x,y,0));
            assert!(near(m,x+44.,y,3));assert!(!near(m,x+44.1,y,3));
            assert!(!near(m,x,y,1));
            let (px,py,l)=crate::harbor::arrival(m.island).unwrap();
            assert_eq!(region(px,py,l),Some(m.island));
        }
        assert!(definition(0).is_none());assert!(definition(5).is_none());
        assert_eq!(region(1050.,1050.,2),None);assert_eq!(region(9712.5,7637.5,0),None);
    }
    #[test]
    fn acceptance_regional_credit_and_one_time_reward(){
        let mut b=Book::default();let m=definition(1).unwrap();
        assert!(b.interact(m,true).is_err());
        b.credit(1,event());assert_eq!(b.0[0].count,0);
        assert_eq!(b.interact(m,false),Ok(None));
        b.credit(2,event());assert_eq!(b.0[0].count,0);
        b.credit(1,CatchEvent{weight:199,..event()});assert_eq!(b.0[0].count,0);
        b.credit(1,CatchEvent{won:false,..event()});assert_eq!(b.0[0].count,0);
        b.credit(1,event());assert_eq!(b.0[0],Progress{state:State::Active,count:1});
        assert!(b.interact(m,true).is_err());
        b.credit(1,event());assert_eq!(b.0[0],Progress{state:State::Ready,count:2});
        assert_eq!(b.interact(m,true),Ok(Some((25,2))));
        assert!(b.interact(m,true).is_err());b.credit(1,event());
        assert_eq!(b.0[0],Progress{state:State::Complete,count:2});
    }
    #[test]
    fn control_cooperation_and_competition_objectives(){
        let mut b=Book::default();
        for id in 2..=4{b.interact(definition(id).unwrap(),false).unwrap();}
        b.credit(2,CatchEvent{breaks:1,..event()});assert_eq!(b.0[1].count,0);
        b.credit(2,event());b.credit(2,event());assert_eq!(b.0[1].state,State::Ready);
        b.credit(3,CatchEvent{won:false,role:2,score:4,total:100,..event()});assert_eq!(b.0[2].count,0);
        b.credit(3,CatchEvent{won:false,role:3,score:90,..event()});assert_eq!(b.0[2].count,0);
        b.credit(3,CatchEvent{won:false,role:2,score:5,total:100,..event()});assert_eq!(b.0[2].state,State::Ready);
        let mut solo=Book::default();solo.interact(definition(3).unwrap(),false).unwrap();
        for _ in 0..3{solo.credit(3,event());}assert_eq!(solo.0[2].state,State::Ready);
        b.credit(4,CatchEvent{weight:349,..event()});assert_eq!(b.0[3].count,0);
        b.credit(4,event());assert_eq!(b.0[3].state,State::Ready);
    }
}
