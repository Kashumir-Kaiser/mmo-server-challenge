//! Explicit regional encounters. Static definitions are shared with the client.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug,Deserialize)]
pub struct Phase {
    pub pulls:u32,
    quality:u16,
    weak_cap:u32,
    bonus:u32,
    pub miss_damage:u8,
    pub crew_bonus:u32,
}
impl Phase {
    pub fn effective_pulls(&self,quality:u16,pulls:u32)->u32{
        if quality==0{0}
        else if quality<self.quality{pulls.min(self.weak_cap)}
        else{pulls+self.bonus}
    }
}
#[derive(Debug,Deserialize)]
pub struct Boss {
    pub id:u8,
    pub species:u8,
    pub weight:u32,
    pub value:u32,
    offset:[i32;2],
    radius:f32,
    pub cooldown:u32,
    pub first_coins:u64,
    pub first_parts:u32,
    pub phases:[Phase;3],
}
fn catalog()->&'static [Boss;4]{
    static TABLE:OnceLock<[Boss;4]>=OnceLock::new();
    TABLE.get_or_init(||{
        let defs:[Boss;4]=serde_json::from_str(include_str!("../../../web/bosses.json")).expect("regional bosses");
        for (i,b) in defs.iter().enumerate(){
            assert_eq!(b.id as usize,i+1);assert_eq!(b.species,b.id+17);
            let s=crate::species::definition(b.species).expect("boss species");
            assert_eq!(s.region,b.id);assert_eq!(s.min,b.weight);assert_eq!(s.max,b.weight);
            assert_eq!(s.pulls,b.phases[0].pulls);
            assert!(b.radius>0.&&b.radius<=75.&&b.cooldown>0);
            for p in &b.phases{assert!(p.pulls>0&&p.quality<=150&&p.weak_cap>0&&p.bonus<=2&&p.miss_damage<=1&&p.crew_bonus<=2);}
        }
        defs
    })
}
pub fn definition(id:u8)->Option<&'static Boss>{id.checked_sub(1).and_then(|i|catalog().get(i as usize))}
pub fn by_species(species:u8)->Option<&'static Boss>{if (18..=21).contains(&species){definition(species-17)}else{None}}
pub fn position(b:&Boss)->(f32,f32){
    let i=crate::harbor::islands().iter().find(|i|i.id==b.id).expect("boss island");
    (((i.cx+i.edge+b.offset[0]) as f32+0.5)*25.,((i.cy+b.offset[1]) as f32+0.5)*25.)
}
pub fn near(b:&Boss,x:f32,y:f32,layer:u8)->bool{
    let (px,py)=position(b);layer==1&&(x-px).hypot(y-py)<=b.radius
}
pub fn bit(b:&Boss)->u8{1u8<<(b.id-1)}

#[derive(Default)]
pub struct Record{cleared:u8,ready:[u32;4]}
impl Record{
    pub fn cleared(&self)->u8{self.cleared}
    pub fn ready(&self)->[u32;4]{self.ready}
    pub fn can_attempt(&self,b:&Boss,permits:u8,tick:u32)->Result<(),&'static str>{
        if permits&bit(b)==0{return Err("Complete the school's five main chapters first.");}
        if tick<self.ready[(b.id-1) as usize]{return Err("Your challenge is on cooldown.");}
        Ok(())
    }
    pub fn begin(&mut self,b:&Boss,tick:u32){self.ready[(b.id-1) as usize]=tick.saturating_add(b.cooldown);}
    pub fn clear(&mut self,b:&Boss)->bool{
        if self.cleared&bit(b)!=0{return false;}
        self.cleared|=bit(b);true
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn locations_and_phases(){
        let map=tide::map::TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        for b in catalog(){
            let(x,y)=position(b);
            for (dx,dy) in [(0.,0.),(50.,0.),(-50.,0.),(0.,50.),(0.,-50.)]{
                assert!(map.allowed_at(x+dx,y+dy,1));
                assert_eq!(crate::quest::region(x+dx,y+dy,1),Some(b.id));
                assert!(near(b,x+dx,y+dy,1));assert!(!near(b,x+dx,y+dy,3));
            }
            assert!(!near(b,x+50.1,y,1));
            assert_eq!(by_species(b.species).unwrap().id,b.id);
            for p in &b.phases{assert_eq!(p.effective_pulls(0,5),0);if p.quality>1{assert_eq!(p.effective_pulls(p.quality-1,8),p.weak_cap);}assert_eq!(p.effective_pulls(150,5),5+p.bonus);}
        }
        assert!(by_species(17).is_none());assert!(definition(0).is_none());assert!(definition(5).is_none());
    }
    #[test]
    fn permit_cooldown_and_one_time_clear(){
        let b=definition(2).unwrap();let mut r=Record::default();
        assert!(r.can_attempt(b,1,0).is_err());assert!(r.can_attempt(b,2,0).is_ok());
        r.begin(b,10);assert!(r.can_attempt(b,2,1809).is_err());assert!(r.can_attempt(b,2,1810).is_ok());
        assert!(r.clear(b));assert!(!r.clear(b));assert_eq!(r.cleared(),2);assert_eq!(r.ready(),[0,1810,0,0]);
    }
}
