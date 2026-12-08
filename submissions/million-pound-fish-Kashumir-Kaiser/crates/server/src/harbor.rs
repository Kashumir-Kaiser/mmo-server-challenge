//! Starter harbor positions, matching tools/map.py and web/world-layout.js.
pub const SECTORS: [(u32,u32);12] = [(0,0),(2,0),(5,0),(7,0),(0,2),(7,2),(0,5),(7,5),(0,7),(2,7),(5,7),(7,7)];
pub const FERRY_FARE: u64 = 25;
pub const FERRY_ARRIVAL: (f32,f32) = (5000.,4500.);
pub fn starter_at(x:f32,y:f32)->bool {
    if !x.is_finite() || !y.is_finite() || !(0.0..10000.).contains(&x) || !(0.0..10000.).contains(&y) {return false;}
    let ix=(x/1250.) as u32;
    let iy=(y/1250.) as u32;
    SECTORS.contains(&(ix,iy))
}
pub fn spawn(index:usize)->(f32,f32) {
    let (ix,iy)=SECTORS[index % SECTORS.len()];
    (ix as f32*1250.+612.5,iy as f32*1250.+612.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tide::map::TerrainMap;

    #[test]
    fn starter_map_follows_core_contract() {
        let map = TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        map.validate().expect("starter terrain satisfies official validator");
        assert!(map.is_free(0));
        assert!(!map.is_free(1));
        assert!(!map.is_free(2));
        for index in 0..SECTORS.len() {
            let (x,y) = spawn(index);
            assert!(starter_at(x,y));
            assert!(map.allowed_at(x,y,0));
            assert!(!map.allowed_at(x,y,1));
            // Solid pier, then a reachable shared cell to test locked skiffs.
            assert!(map.allowed_at(x+300.,y,0));
            assert!(!map.allowed_at(x+300.,y,1));
            assert!(map.allowed_at(x+300.,y+25.,0));
            assert!(map.allowed_at(x+300.,y+25.,1));
        }
        assert!(map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,1));
        assert!(map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,2));
        assert!(!map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,0));
    }
}
