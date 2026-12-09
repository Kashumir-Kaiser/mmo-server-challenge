//! Specialized scalar movement for the frozen terrain contract.
//! No approximate reciprocal, fast-math or changed collision priority.
//! Keep the common crate's step_terrain as the independent reference.
use tide::{core::core, map::TerrainMap};

const SIZE: f32 = 10000.0;
const STEP: f32 = 5.0;
const CELL: f32 = 25.0;
const GRID: usize = 400;

#[derive(Clone,Copy,Debug)]
pub enum Movement { Reference, Specialized, Table, Cached }
impl Movement {
    pub fn name(self)->&'static str {
        match self {Self::Reference=>"reference",Self::Specialized=>"specialized",Self::Table=>"table",Self::Cached=>"cached"}
    }
    pub fn cached(self)->bool {matches!(self,Self::Cached)}
}

pub fn configured() -> Movement {
    let c = core();
    assert_eq!(c.world.size as f32, SIZE);
    assert_eq!(c.step() as f32, STEP);
    assert_eq!(c.terrain.cell as f32, CELL);
    assert_eq!(c.terrain.grid, GRID);
    match std::env::var("TIDE_MOVEMENT").as_deref().unwrap_or("specialized") {
        "specialized"=>Movement::Specialized,
        "reference"=>Movement::Reference,
        "table"=>Movement::Table,
        "cached"=>Movement::Cached,
        v=>panic!("unknown TIDE_MOVEMENT={v}; use specialized, reference, table or cached"),
    }
}

#[inline]
fn cell(v: f32) -> usize {
    // Rust's float-to-unsigned cast saturates negatives to zero and
    // truncates positive values, so this equals floor().clamp() followed
    // by conversion for the authoritative f32 coordinates.
    ((v / CELL) as usize).min(GRID - 1)
}

#[inline]
pub fn step(map: &TerrainMap, x: f32, y: f32, dx: f32, dy: f32, layer: u8) -> (f32, f32) {
    let tx = (x + dx * STEP).clamp(0., SIZE);
    let ty = (y + dy * STEP).clamp(0., SIZE);
    let (col, row) = (cell(tx), cell(ty));
    if map.allowed(row * GRID + col, layer) { return (tx, ty); }
    // Same X-before-Y slide rule as the reference. Reuse the already
    // rounded proposed coordinates/cells instead of calculating them twice.
    if dx != 0. && map.allowed(cell(y) * GRID + col, layer) { return (tx, y); }
    if dy != 0. && map.allowed(row * GRID + cell(x), layer) { return (x, ty); }
    (x, y)
}

// Exact thresholds for the reference *rounded f32 division*. For each
// c=1..399, find the first representable nonnegative f32 whose reference
// cell is at least c. Positive finite f32 bit patterns are ordered by
// value, and division by positive 25 is monotone. Build once, not per tick.
pub struct AxisTable { lower:[f32;GRID+1] }
impl AxisTable {
    pub fn new()->Self {
        let mut lower=[0.;GRID+1];
        for (c,bound) in lower.iter_mut().enumerate().take(GRID).skip(1) {
            let mut lo=0u32;let mut hi=SIZE.to_bits();
            while lo<hi {
                let mid=lo+(hi-lo)/2;
                if cell(f32::from_bits(mid))>=c {hi=mid;}else{lo=mid+1;}
            }
            *bound=f32::from_bits(lo);
        }
        lower[GRID]=f32::INFINITY; // the clamped final cell includes SIZE
        Self{lower}
    }
    #[inline]
    fn locate(&self,v:f32)->usize {
        // The exact quotient's floor is floor(v)/25 for v>=0. The
        // rounded quotient can only cross upward over the next integer:
        // at q<=400 its rounding error is strictly less than 1.
        // The one precomputed comparison recovers that rounding case.
        debug_assert!(v.is_finite()&&(0. ..=SIZE).contains(&v));
        let c=((v as u32/25) as usize).min(GRID-1);
        if c<GRID-1&&v>=self.lower[c+1] {c+1}else{c}
    }
    #[inline]
    fn near(&self,v:f32,hint:usize)->usize {
        // A hint is never trusted without checking the exact interval.
        // Even a teleport or a reused slot cannot produce a wrong cell.
        if hint<GRID {
            if v>=self.lower[hint] {
                if v<self.lower[hint+1] {return hint;}
                if hint+1<GRID&&v<self.lower[hint+2] {return hint+1;}
            } else if hint>0&&v>=self.lower[hint-1] {return hint-1;}
        }
        self.locate(v)
    }
}

pub const NO_CELL:u32=u32::MAX;
#[inline]
fn cached_axes(cache:u32)->(usize,usize) {
    ((cache&511) as usize,(cache>>9) as usize)
}
#[inline]
fn save_axes(cache:&mut u32,col:usize,row:usize) {
    *cache=((row as u32)<<9)|col as u32;
}
#[inline]
pub fn step_indexed(map:&TerrainMap,table:&AxisTable,cache:&mut u32,use_cache:bool,
                    x:f32,y:f32,dx:f32,dy:f32,layer:u8)->(f32,f32) {
    let tx=(x+dx*STEP).clamp(0.,SIZE);
    let ty=(y+dy*STEP).clamp(0.,SIZE);
    let (hint_col,hint_row)=cached_axes(*cache);
    let locate=|v:f32,hint:usize|if use_cache{table.near(v,hint)}else{table.locate(v)};
    let col=locate(tx,hint_col);let row=locate(ty,hint_row);
    if map.allowed(row*GRID+col,layer) {
        if use_cache {save_axes(cache,col,row);}
        return (tx,ty);
    }
    // The original collision priority is full step, X slide, Y slide,
    // then no movement. Resolve the unchanged coordinate only if needed.
    if dx!=0. {
        let old_row=locate(y,hint_row);
        if map.allowed(old_row*GRID+col,layer) {
            if use_cache {save_axes(cache,col,old_row);}
            return (tx,y);
        }
    }
    if dy!=0. {
        let old_col=locate(x,hint_col);
        if map.allowed(row*GRID+old_col,layer) {
            if use_cache {save_axes(cache,old_col,row);}
            return (x,ty);
        }
    }
    if use_cache {save_axes(cache,locate(x,hint_col),locate(y,hint_row));}
    (x,y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tide::{core::{step_terrain, unit_dir}, rng::SplitMix64};

    #[test]
    fn table_thresholds_match_reference_at_every_boundary() {
        let table=AxisTable::new();
        for c in 1..GRID {
            let boundary=table.lower[c].to_bits();
            assert_eq!(cell(f32::from_bits(boundary-1)),c-1);
            assert_eq!(cell(f32::from_bits(boundary)),c);
            for bits in boundary-32..=boundary+32 {
                let v=f32::from_bits(bits);
                assert_eq!(table.locate(v),cell(v));
                for hint in [c-1,c,(c+1).min(GRID-1),0,399,511,usize::MAX] {
                    assert_eq!(table.near(v,hint),cell(v));
                }
            }
        }
        assert_eq!(table.locate(0.),0);assert_eq!(table.locate(SIZE),GRID-1);
    }

    #[test]
    fn specialized_matches_reference_bitwise() {
        let _ = configured(); // check compiled constants against core.json
        let mut rng = SplitMix64(9182);
        let map = TerrainMap::from_cells((0..GRID * GRID)
            .map(|_| rng.below(16) as u8).collect());
        let open = TerrainMap::open();
        let table=AxisTable::new();
        let mut cache=NO_CELL;
        let mut coords = vec![0., SIZE];
        for k in 1..=GRID {
            let v = k as f32 * CELL;
            coords.push(f32::from_bits(v.to_bits() - 1));
            coords.push(v);
            if v < SIZE { coords.push(f32::from_bits(v.to_bits() + 1)); }
        }
        let dirs = [
            (0.,0.), (1.,0.), (-1.,0.), (0.,1.), (0.,-1.),
            unit_dir(1.,1.), unit_dir(-1.,1.), unit_dir(1.,-1.), unit_dir(-1.,-1.),
        ];
        for m in [&map, &open] {
            for i in 0..100_000 {
                let (x,y) = if i % 2 == 0 {
                    (coords[rng.below(coords.len() as u32) as usize],
                     coords[rng.below(coords.len() as u32) as usize])
                } else {
                    (rng.f64() as f32 * SIZE, rng.f64() as f32 * SIZE)
                };
                let (dx,dy) = if i % 3 == 0 {
                    dirs[rng.below(dirs.len() as u32) as usize]
                } else {
                    unit_dir(rng.f64() as f32 * 2. - 1., rng.f64() as f32 * 2. - 1.)
                };
                let layer = rng.below(5) as u8;
                let a = step(m,x,y,dx,dy,layer);
                let b = step_terrain(m,x,y,dx,dy,layer);
                let t=step_indexed(m,&table,&mut cache,false,x,y,dx,dy,layer);
                let k=step_indexed(m,&table,&mut cache,true,x,y,dx,dy,layer);
                assert_eq!((t.0.to_bits(),t.1.to_bits()),(b.0.to_bits(),b.1.to_bits()));
                assert_eq!((k.0.to_bits(),k.1.to_bits()),(b.0.to_bits(),b.1.to_bits()));
                assert_eq!((a.0.to_bits(),a.1.to_bits()),(b.0.to_bits(),b.1.to_bits()),
                    "x={x} y={y} dx={dx} dy={dy} layer={layer}");
            }
        }
    }
}
