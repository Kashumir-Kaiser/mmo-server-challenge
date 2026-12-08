//! LOCAL TESTING ONLY. This module is absent from normal competition builds.
use std::sync::atomic::{AtomicBool, Ordering};
static ENABLED:AtomicBool=AtomicBool::new(false);
pub fn enable(){ENABLED.store(true,Ordering::Relaxed);}
pub fn enabled()->bool{ENABLED.load(Ordering::Relaxed)}

#[derive(Clone,Copy,serde::Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Preset{Everything,Progression,Fresh,Bosses}

// Only known map locations, never coordinates supplied by a client.
pub fn destination(id:u8)->Option<(f32,f32,u8)>{
    match id{
        0..=4=>crate::harbor::arrival(id),
        5..=8=>crate::bosses::definition(id-4).map(|b|{let(x,y)=crate::bosses::position(b);(x,y,1)}),
        9=>Some((1062.5,1062.5,2)),
        _=>None,
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn all_dev_destinations_are_valid_terrain(){
        let map=tide::map::TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        for id in 0..=9{let(x,y,l)=destination(id).unwrap();assert!(map.allowed_at(x,y,l));}
        assert!(destination(10).is_none());assert!(destination(255).is_none());
    }
}
