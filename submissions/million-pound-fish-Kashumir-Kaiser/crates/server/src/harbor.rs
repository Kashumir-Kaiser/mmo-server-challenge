//! One contiguous starter island. Matches tools/map.py and web/world-layout.js.
pub const COLS: [u32;3] = [330,355,380];
pub const ROWS: [u32;4] = [305,330,355,380];
pub const SECTORS: [(u32,u32);12] = [(330,305),(355,305),(380,305),(330,330),(355,330),(380,330),(330,355),(355,355),(380,355),(330,380),(355,380),(380,380)];
pub const FERRY_FARE: u64 = 25;
// The starter ferry serves the middle waters, not the final region.
pub const FERRY_ARRIVAL: (f32,f32) = (5000.,4500.);
#[derive(serde::Deserialize)]
pub struct Island { pub id:u8, pub name:String, pub cx:i32, pub cy:i32, pub edge:i32 }
pub fn islands()->&'static [Island] {
    static ISLANDS: std::sync::OnceLock<Vec<Island>> = std::sync::OnceLock::new();
    ISLANDS.get_or_init(|| serde_json::from_str(include_str!("../../../web/central-islands.json")).expect("central island definitions"))
}
fn center(cx:i32,cy:i32)->(f32,f32) { ((cx as f32+0.5)*25.,(cy as f32+0.5)*25.) }
pub fn central_shop(x:f32,y:f32)->bool {
    islands().iter().any(|i| {let (cx,cy)=center(i.cx+6,i.cy-2);(x-cx).hypot(y-cy)<=39.})
}
pub fn central_pier(x:f32,y:f32)->bool {
    let (cx,cy)=((x/25.).floor() as i32,(y/25.).floor() as i32);
    islands().iter().any(|i|cy==i.cy&&(i.cx+i.edge+1..=i.cx+i.edge+5).contains(&cx))
}
#[cfg(test)]
const ABYSS_CENTER: (f32,f32) = (1050.,1050.);
pub fn district(x:f32,y:f32)->Option<(f32,f32,bool)> {
    if !x.is_finite() || !y.is_finite() {return None;}
    let ix=(((x/25.).floor()-318.)/25.).floor() as i32;
    let iy=(((y/25.).floor()-293.)/25.).floor() as i32;
    if !(0..3).contains(&ix) || !(0..4).contains(&iy) {return None;}
    Some(((COLS[ix as usize] as f32+0.5)*25.,(ROWS[iy as usize] as f32+0.5)*25.,ix==2))
}
pub fn spawn(index:usize)->(f32,f32) {
    let (x,y)=SECTORS[index % SECTORS.len()];
    ((x as f32+0.5)*25.,(y as f32+0.5)*25.)
}
#[cfg(test)]
mod tests {
    use super::*;
    use tide::map::TerrainMap;
    #[test]
    fn starter_map_follows_core_contract() {
        let map=TerrainMap::parse(include_str!("../../../terrain.txt")).unwrap();
        map.validate().expect("starter island satisfies official validator");
        assert!(map.is_free(0)); assert!(!map.is_free(1)); assert!(!map.is_free(2)); assert!(!map.is_free(3));
        for index in 0..SECTORS.len() {
            let (x,y)=spawn(index);
            assert!(map.allowed_at(x,y,0)); assert!(!map.allowed_at(x,y,1));
            let (cx,cy,coastal)=district(x,y).unwrap();
            assert_eq!((x,y),(cx,cy));
            if coastal {
                assert!(map.allowed_at(x+300.,y,0)); assert!(!map.allowed_at(x+300.,y,1));
                assert!(map.allowed_at(x+300.,y+25.,0)); assert!(map.allowed_at(x+300.,y+25.,1));
            }
        }
        assert!(district(612.5,612.5).is_none());
        assert!(map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,1));
        assert!(!map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,2));
        assert!(map.allowed_at(ABYSS_CENTER.0,ABYSS_CENTER.1,1));
        assert!(map.allowed_at(ABYSS_CENTER.0,ABYSS_CENTER.1,2));
        assert!(!map.allowed_at(ABYSS_CENTER.0,ABYSS_CENTER.1,0));
        assert!(!map.allowed_at(5000.,5000.,2));
        assert!(!map.allowed_at(FERRY_ARRIVAL.0,FERRY_ARRIVAL.1,0));
        assert_eq!(islands().len(),4);
        for i in islands() {
            let (x,y)=center(i.cx+i.edge+3,i.cy);
            assert!(map.allowed_at(x,y,3)); assert!(!map.allowed_at(x,y,0)); assert!(!map.allowed_at(x,y,1));
            assert!(central_pier(x,y));
            let (sx,sy)=center(i.cx+i.edge+5,i.cy+1);
            assert!(map.allowed_at(sx,sy,1)); assert!(map.allowed_at(sx,sy,3));
            assert!(!map.allowed_at(sx,sy,0)); assert!(!central_pier(sx,sy));
            let (mx,my)=center(i.cx+6,i.cy-2);
            assert!(map.allowed_at(mx,my,3)); assert!(central_shop(mx,my));
        }
    }
}
