//! Static inn services and purchased survey charts. No time simulation.
use serde::Deserialize;
use std::sync::OnceLock;
#[derive(Debug,Deserialize)]
pub struct Inn{pub id:u8,pub region:u8,cell:[i32;2],pub layer:u8}
#[derive(Debug,Deserialize)]
pub struct Meal{pub item:u8,pub quantity:u8,pub coins:u64,pub rank:u8}
#[derive(Debug,Deserialize)]
pub struct Chapter{pub region:u8,pub chart_cost:u64,pub meal:Meal}
#[derive(Deserialize)]
struct Rules{window_ticks:u32,chart_standing:u8,radius:f32,inns:[Inn;7],chapters:[Chapter;5]}
fn rules()->&'static Rules{
    static DATA:OnceLock<Rules>=OnceLock::new();
    DATA.get_or_init(||{
        let r:Rules=serde_json::from_str(include_str!("../../../web/taverns.json")).expect("tavern rules");
        assert_eq!((r.window_ticks,r.chart_standing,r.radius),(6000,3,44.));
        for(i,d)in r.inns.iter().enumerate(){assert_eq!(d.id,i as u8);assert_eq!(d.region,if i<3{0}else{i as u8-2});assert_eq!(d.layer,if i<3{0}else{3});}
        for(i,c)in r.chapters.iter().enumerate(){assert_eq!(c.region,i as u8);assert_eq!(c.chart_cost,[0,60,75,90,110][i]);assert!((4..=6).contains(&c.meal.item)&&c.meal.quantity==2&&c.meal.coins>0&&(1..=2).contains(&c.meal.rank));}
        r
    })
}
pub fn inn(id:u8)->Option<&'static Inn>{rules().inns.get(id as usize)}
pub fn chapter(region:u8)->Option<&'static Chapter>{rules().chapters.get(region as usize)}
pub fn position(d:&Inn)->(f32,f32){((d.cell[0] as f32+0.5)*25.,(d.cell[1] as f32+0.5)*25.)}
pub fn near(d:&Inn,x:f32,y:f32,layer:u8)->bool{let(a,b)=position(d);layer==d.layer&&(x-a).hypot(y-b)<=rules().radius}
pub fn window(tick:u32)->u32{tick/rules().window_ticks}
#[derive(Default,Debug)]
pub struct Book{charts:u8,meals:[Option<u32>;5]}
impl Book{
    pub fn charts(&self)->u8{self.charts}
    pub fn served(&self,region:u8,tick:u32)->bool{self.meals.get(region as usize).is_some_and(|w|w.is_some_and(|n|n>=window(tick)))}
    pub fn buy_chart(&mut self,region:u8,licensed:bool,standing:u8,discovered:u8,cash:&mut u64)->Result<(),&'static str>{
        let c=chapter(region).filter(|c|c.chart_cost>0).ok_or("No secret survey chart in this region.")?;
        let bit=1u8<<(region-1);
        if !licensed||standing<rules().chart_standing{return Err("Earn a skiff license and 3 local standing first.");}
        if (self.charts|discovered)&bit!=0{return Err("You already know this ground.");}
        if *cash<c.chart_cost{return Err("Not enough coins for the survey.");}
        *cash-=c.chart_cost;self.charts|=bit;Ok(())
    }
    pub fn prepare_meal(&self,region:u8,requested:u32,tick:u32,licensed:bool,rank:u8,cash:u64)->Result<&'static Meal,&'static str>{
        let m=&chapter(region).ok_or("Unknown chapter.")?.meal;
        if requested!=window(tick){return Err("The provision window changed. Refresh the inn board.");}
        if !licensed||rank<m.rank{return Err("Skiff license or cultivation requirement not met.");}
        if self.served(region,tick){return Err("Already purchased this region's meal pack in this window.");}
        if cash<m.coins{return Err("Not enough coins.");}
        Ok(m)
    }
    pub fn complete_meal(&mut self,region:u8,tick:u32){self.meals[region as usize]=Some(window(tick));}
    #[cfg(feature="devtools")]
    pub fn dev_everything()->Self{Self{charts:15,..Self::default()}}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn inn_sites_are_walkable_and_chart_and_meal_gates_are_one_time(){
        let map=tide::map::TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        for d in &rules().inns{let(x,y)=position(d);assert!(map.allowed_at(x,y,d.layer));assert!(near(d,x,y,d.layer));assert!(!near(d,x+45.,y,d.layer));assert!(!near(d,x,y,1));}
        let mut b=Book::default();let mut cash=1000;
        assert!(b.buy_chart(0,true,99,0,&mut cash).is_err());
        for region in 1..5{
            let bit=1<<(region-1);let cost=chapter(region).unwrap().chart_cost;
            assert!(b.buy_chart(region,true,2,0,&mut cash).is_err());
            assert!(b.buy_chart(region,false,99,0,&mut cash).is_err());
            assert!(b.buy_chart(region,true,99,bit,&mut cash).is_err());
            let before=cash;b.buy_chart(region,true,3,0,&mut cash).unwrap();assert_eq!(cash,before-cost);
            assert!(b.buy_chart(region,true,3,0,&mut cash).is_err());assert_eq!(cash,before-cost);
        }
        assert_eq!(b.charts(),15);
        for region in 0..5{
            assert!(b.prepare_meal(region,0,6000,true,8,1000).is_err());
            assert!(b.prepare_meal(region,1,6000,false,8,1000).is_err());
            assert!(b.prepare_meal(region,1,6000,true,0,1000).is_err());
            assert!(b.prepare_meal(region,1,6000,true,8,0).is_err());
            assert!(b.prepare_meal(region,1,6000,true,8,1000).is_ok());b.complete_meal(region,6000);
            assert!(b.prepare_meal(region,1,6001,true,8,1000).is_err());assert!(b.prepare_meal(region,2,12000,true,8,1000).is_ok());
        }
    }
}
