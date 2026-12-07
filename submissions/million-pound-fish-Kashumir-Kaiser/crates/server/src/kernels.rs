//! Scalar reference for visibility range classification; the fixed-width
//! interface permits a later AVX2/AVX-512 or generated C implementation.
pub const LANES: usize = 16;
pub const ENTRY_SQ: f32 = 150.0 * 150.0;

// Bit i denotes lane i; unused tail bits are always zero. Coordinates are
// finite, as guaranteed by authoritative movement. No FMA or fast-math:
// preserve the original two rounded products followed by addition.
#[inline]
pub fn candidate_masks(xs: &[f32], ys: &[f32], px: f32, py: f32, radius_sq: f32) -> (u16, u16) {
    debug_assert_eq!(xs.len(), ys.len());
    debug_assert!(xs.len() <= LANES);
    let mut outer = 0u16;
    let mut entry = 0u16;
    for (i, (&x, &y)) in xs.iter().zip(ys).enumerate() {
        let dx = x - px;
        let dy = y - py;
        let d = dx * dx + dy * dy;
        if d <= radius_sq {
            let bit = 1u16 << i;
            outer |= bit;
            if d <= ENTRY_SQ { entry |= bit; }
        }
    }
    (outer, entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inclusive_boundaries_and_partial_vectors() {
        let xs = [0., 49.999, 50., 50.001, 149.999, 150., 150.001, 155., 155.001];
        let ys = [0.; 9];
        assert_eq!(candidate_masks(&xs, &ys, 0., 0., 2500.), (0b111, 0b111));
        assert_eq!(candidate_masks(&xs, &ys, 0., 0., 24025.), (0b11111111, 0b111111));
        assert_eq!(candidate_masks(&[], &[], 0., 0., 24025.), (0, 0));
        assert_eq!(candidate_masks(&[90., 120.], &[120., 90.], 0., 0., 24025.), (3, 3));
    }
    #[test]
    fn scalar_masks_match_original_arithmetic() {
        let mut rng = tide::rng::SplitMix64(42);
        for n in 0..=LANES {
            for _ in 0..1000 {
                let px = rng.f64() as f32 * 10000.;
                let py = rng.f64() as f32 * 10000.;
                let mut xs = [0.; LANES];
                let mut ys = [0.; LANES];
                for i in 0..n {
                    xs[i] = (px + (rng.f64() as f32 - 0.5) * 400.).clamp(0., 10000.);
                    ys[i] = (py + (rng.f64() as f32 - 0.5) * 400.).clamp(0., 10000.);
                }
                for radius in [50f32, 155.] {
                    let (outer, entry) = candidate_masks(&xs[..n], &ys[..n], px, py, radius * radius);
                    let mut want = (0u16, 0u16);
                    for i in 0..n {
                        let d = (xs[i] - px).powi(2) + (ys[i] - py).powi(2);
                        if d <= radius * radius {
                            want.0 |= 1 << i;
                            if d <= ENTRY_SQ { want.1 |= 1 << i; }
                        }
                    }
                    assert_eq!((outer, entry), want);
                }
            }
        }
    }
}
