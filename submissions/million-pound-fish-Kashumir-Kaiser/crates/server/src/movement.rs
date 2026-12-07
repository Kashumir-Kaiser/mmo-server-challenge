//! Specialized scalar movement for the frozen terrain contract.
//! No approximate reciprocal, fast-math or changed collision priority.
//! Keep the common crate's step_terrain as the independent reference.
use tide::{core::core, map::TerrainMap};

const SIZE: f32 = 10000.0;
const STEP: f32 = 5.0;
const CELL: f32 = 25.0;
const GRID: usize = 400;

pub fn configured() -> bool {
    let c = core();
    assert_eq!(c.world.size as f32, SIZE);
    assert_eq!(c.step() as f32, STEP);
    assert_eq!(c.terrain.cell as f32, CELL);
    assert_eq!(c.terrain.grid, GRID);
    match std::env::var("TIDE_MOVEMENT").as_deref().unwrap_or("specialized") {
        "specialized" => true,
        "reference" => false,
        v => panic!("unknown TIDE_MOVEMENT={v}; use specialized or reference"),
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

#[cfg(test)]
mod tests {
    use super::*;
    use tide::{core::{step_terrain, unit_dir}, rng::SplitMix64};

    #[test]
    fn specialized_matches_reference_bitwise() {
        let _ = configured(); // check compiled constants against core.json
        let mut rng = SplitMix64(9182);
        let map = TerrainMap::from_cells((0..GRID * GRID)
            .map(|_| rng.below(16) as u8).collect());
        let open = TerrainMap::open();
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
                assert_eq!((a.0.to_bits(),a.1.to_bits()),(b.0.to_bits(),b.1.to_bits()),
                    "x={x} y={y} dx={dx} dy={dy} layer={layer}");
            }
        }
    }
}
