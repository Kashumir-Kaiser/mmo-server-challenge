//! LOCAL TESTING ONLY. This module is absent from normal competition builds.
use std::sync::atomic::{AtomicBool, Ordering};
static ENABLED:AtomicBool=AtomicBool::new(false);
pub fn enable(){ENABLED.store(true,Ordering::Relaxed);}
pub fn enabled()->bool{ENABLED.load(Ordering::Relaxed)}

#[derive(Clone,Copy,serde::Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Preset{Everything,Progression,Fresh,Bosses}

// A local player's movement multiplier; ordinary core movement is untouched.
pub const SPEEDS:[u8;5]=[1,2,4,8,16];
pub fn valid_speed(speed:u8)->bool{SPEEDS.contains(&speed)}
pub fn step(map:&tide::map::TerrainMap,mut x:f32,mut y:f32,dir:(f32,f32),layer:u8,speed:u8)->(f32,f32){
    let steps=if valid_speed(speed){speed}else{1};
    for _ in 0..steps{
        let next=tide::core::step_terrain(map,x,y,dir.0,dir.1,layer);
        if next==(x,y){break;}
        (x,y)=next;
    }
    (x,y)
}

// Only known map locations, never coordinates supplied by a client.
pub fn destination(id:u8)->Option<(f32,f32,u8)>{
    match id{
        0..=4=>crate::harbor::arrival(id),
        5..=8=>crate::bosses::definition(id-4).map(|b|{let(x,y)=crate::bosses::position(b);(x,y,1)}),
        9=>Some((1062.5,1062.5,2)),
        10..=13=>crate::species::depth_sample(id-10).map(|(x,y)|(x,y,2)),
        _=>None,
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn accelerated_steps_never_skip_blocked_cells(){
        let mut map=tide::map::TerrainMap::open();
        assert_eq!(step(&map,50.,110.,(1.,0.),0,16),(130.,110.));
        assert_eq!(step(&map,50.,110.,(1.,0.),0,1),(55.,110.));
        map.set(4,4,2);
        assert_eq!(step(&map,50.,110.,(1.,0.),0,16),(95.,110.));
        assert_eq!(step(&map,50.,110.,(1.,0.),0,255),(55.,110.));
        assert!(!valid_speed(0)&&!valid_speed(3)&&!valid_speed(255));
    }
    #[test]
    fn all_dev_destinations_are_valid_terrain(){
        let map=tide::map::TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        for id in 0..=13{let(x,y,l)=destination(id).unwrap();assert!(map.allowed_at(x,y,l));if id>=10{assert_eq!(crate::species::depth_zone(x,y),Some(id-10));}}
        assert!(destination(14).is_none());assert!(destination(255).is_none());
    }
}
