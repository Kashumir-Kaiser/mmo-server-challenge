//! Four optional component slots. Ownership is a bounded bitset; all
//! effects are evaluated only at encounter creation or check settlement.
use serde::Deserialize;
use std::sync::OnceLock;
pub const COUNT:usize=12;
pub const SLOT_COUNT:usize=4;
#[derive(Clone,Copy,Default,Debug,Deserialize)]
#[serde(default)]
pub struct Effects{
    pub pulls:u32,pub quality:u16,pub score_pct:u32,pub opening_pulls:u32,
    pub reel_saving:u8,pub reel_relief:u8,pub damage_limit:u8,pub focus:u8,pub endurance:u8,
}
#[derive(Debug,Deserialize)]
pub struct Component{
    pub id:u8,pub slot:u8,pub tier:u8,pub region:u8,
    pub coins:u64,pub materials:u32,pub parts:u32,
    pub min_rank:u8,pub min_blank:u8,pub min_line:u8,
    pub effects:Effects,
}
fn catalog()->&'static [Component;COUNT]{
    static DATA:OnceLock<[Component;COUNT]>=OnceLock::new();
    DATA.get_or_init(||{
        let defs:[Component;COUNT]=serde_json::from_str(include_str!("../../../web/tackle.json")).expect("component catalog");
        for (i,d) in defs.iter().enumerate(){
            assert_eq!(d.id as usize,i+1);assert_eq!(d.slot as usize,i/3);assert_eq!(d.tier as usize,i%3);
            assert!((1..=4).contains(&d.region)&&d.coins>0&&d.materials>0);
            assert_eq!(d.parts==0,d.tier==0);
            assert!(d.min_rank<=8&&d.min_blank<=4&&d.min_line<=4);
            let e=d.effects;
            assert!(e.pulls<=1&&e.opening_pulls<=1&&e.quality<=150&&e.score_pct<=18&&e.reel_saving<=2&&e.reel_relief<=3&&e.damage_limit<=2&&e.focus<=8&&e.endurance<=15);
            assert!(match d.slot{
                0=>e.score_pct==0&&e.opening_pulls==0&&e.reel_relief==0&&e.damage_limit==0&&e.focus==0&&e.endurance==0,
                1=>e.pulls==0&&e.reel_saving==0&&e.reel_relief==0&&e.damage_limit==0&&e.focus==0&&e.endurance==0,
                2=>e.pulls==0&&e.score_pct==0&&e.opening_pulls==0&&e.reel_saving==0&&e.focus==0&&e.endurance==0,
                3=>e.pulls==0&&e.score_pct==0&&e.opening_pulls==0&&e.reel_saving==0&&e.reel_relief==0&&e.damage_limit==0,
                _=>false,
            });
        }
        defs
    })
}
pub fn definition(id:u8)->Option<&'static Component>{id.checked_sub(1).and_then(|i|catalog().get(i as usize))}
#[derive(Clone,Copy)]
pub struct Access{
    pub license:bool,pub rank:u8,pub blank:u8,pub line:u8,pub blueprints:u8,pub boss_cleared:u8,pub region:u8,
}
#[derive(Default,Debug)]
pub struct Loadout{owned:u16,active:[u8;SLOT_COUNT],pub revision:u32}
impl Loadout{
    pub fn snapshot(&self,rank:u8)->(u16,[u8;SLOT_COUNT],u32,u8){(self.owned,self.active,self.revision,rank)}
    fn owns(&self,id:u8)->bool{definition(id).is_some()&&self.owned&(1u16<<(id-1))!=0}
    fn next(&self,revision:u32)->Result<u32,&'static str>{
        if revision!=self.revision{return Err("Loadout changed. Review your components.");}
        self.revision.checked_add(1).ok_or("Transaction limit reached.")
    }
    pub fn forge(&mut self,id:u8,revision:u32,a:Access,cash:&mut u64,material:&mut u32,parts:&mut [u32;4])->Result<(),&'static str>{
        let next=self.next(revision)?;
        let d=definition(id).ok_or("Unknown component.")?;
        if self.owns(id){return Err("You already own this component.");}
        if !a.license{return Err("Earn your skiff license first.");}
        if a.rank<d.min_rank||a.blank<d.min_blank||a.line<d.min_line{return Err("Cultivation or base gear requirement not met.");}
        let region=(d.region-1) as usize;let bit=1u8<<region;
        if d.tier>0{
            if a.region!=d.region{return Err("Forge this component at its home island market.");}
            if a.blueprints&bit==0{return Err("Discover the local rare fish blueprint first.");}
            if d.tier==2&&a.boss_cleared&bit==0{return Err("Clear the local guardian first.");}
        }
        if *cash<d.coins||*material<d.materials||parts[region]<d.parts{return Err("Not enough coins, materials or regional parts.");}
        *cash-=d.coins;*material-=d.materials;parts[region]-=d.parts;
        self.owned|=1u16<<(id-1);self.revision=next;Ok(())
    }
    pub fn equip(&mut self,slot:u8,id:u8,revision:u32)->Result<(),&'static str>{
        let next=self.next(revision)?;
        if slot as usize>=SLOT_COUNT{return Err("Unknown component slot.");}
        if id!=0&&(!self.owns(id)||definition(id).unwrap().slot!=slot){return Err("Component not owned or wrong slot.");}
        if self.active[slot as usize]==id{return Err("Component is unchanged.");}
        self.active[slot as usize]=id;self.revision=next;Ok(())
    }
    #[cfg(feature="devtools")]
    pub fn dev_everything()->Self{Self{owned:(1u16<<COUNT)-1,active:[0;SLOT_COUNT],revision:0}}
    fn effect(&self,slot:usize)->Effects{definition(self.active[slot]).map_or_else(Effects::default,|d|d.effects)}
    pub fn line_capacity(&self)->u8{self.effect(2).damage_limit}
    pub fn start_focus(&self)->u8{self.effect(3).focus}
    pub fn endurance(&self)->u8{self.effect(3).endurance}
    pub fn reel_saving(&self)->u8{self.effect(0).reel_saving}
    pub fn reel_relief(&self)->u8{self.effect(2).reel_relief}
    pub fn success(&self,quality:u16,opening:bool,score:u32,pulls:u32)->(u32,u32){
        if quality==0{return (score,pulls);}
        let reel=self.effect(0);let hook=self.effect(1);
        let bonus=if quality>=hook.quality{hook.score_pct}else{0};
        let extra=if quality>=reel.quality{reel.pulls}else{0};
        (score.saturating_add(score*bonus/100),pulls+extra+if opening{hook.opening_pulls}else{0})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn access()->Access{Access{license:true,rank:8,blank:4,line:4,blueprints:15,boss_cleared:15,region:1}}
    #[test]
    fn forge_is_atomic_and_revision_safe(){
        let mut l=Loadout::default();let(mut cash,mut mat,mut parts)=(3000,100,[50;4]);
        let a=access();
        for denied in [Access{license:false,..a},Access{rank:3,..a},Access{blank:2,..a},Access{line:2,..a},Access{region:2,..a},Access{blueprints:0,..a},Access{boss_cleared:0,..a}]{
            assert!(l.forge(3,0,denied,&mut cash,&mut mat,&mut parts).is_err());
        }
        assert_eq!((cash,mat,parts),(3000,100,[50;4]));
        l.forge(3,0,a,&mut cash,&mut mat,&mut parts).unwrap();
        assert_eq!((cash,mat,parts),(1900,72,[38,50,50,50]));
        assert!(l.forge(3,0,a,&mut cash,&mut mat,&mut parts).is_err());
        assert!(l.forge(3,1,a,&mut cash,&mut mat,&mut parts).is_err());
        assert!(l.equip(1,3,1).is_err());assert!(l.equip(0,1,1).is_err());
        l.equip(0,3,1).unwrap();assert!(l.equip(0,0,1).is_err());
        assert_eq!(l.success(119,false,100,3),(100,3));
        assert_eq!(l.success(120,false,100,3),(100,4));assert_eq!(l.reel_saving(),1);
        l.equip(0,0,2).unwrap();assert_eq!(l.success(150,false,100,3),(100,3));
    }
    #[test]
    fn slots_are_exclusive_and_effects_have_context(){
        let mut l=Loadout{owned:(1u16<<COUNT)-1,active:[0;4],revision:0};
        l.equip(0,3,0).unwrap();l.equip(1,5,1).unwrap();l.equip(2,9,2).unwrap();l.equip(3,12,3).unwrap();
        assert_eq!(l.snapshot(8),(4095,[3,5,9,12],4,8));
        assert_eq!((l.line_capacity(),l.start_focus(),l.endurance()),(2,8,10));
        assert_eq!(l.success(150,true,100,5),(100,7));assert_eq!(l.success(150,false,100,5),(100,6));
        assert_eq!(l.success(0,true,0,0),(0,0));
        l.equip(1,6,4).unwrap();assert_eq!(l.success(125,true,100,5),(118,6));
        l.equip(2,8,5).unwrap();assert_eq!((l.line_capacity(),l.reel_relief()),(0,3));
        l.equip(3,11,6).unwrap();assert_eq!((l.start_focus(),l.endurance()),(0,15));
    }
}
