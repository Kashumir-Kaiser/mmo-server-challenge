//! Shared tuning for the foundation pass. No new per-tick work or account state.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct Upgrade {
    pub materials: u32,
    pub coins: u64,
}
#[derive(Deserialize)]
struct Balance {
    upgrades: [Upgrade; 4],
    rod_quality: [u16; 5],
    shoal_weight_step: u32,
    regional_weight_bonus: u32,
    leviathan_pulls: [u32; LEVIATHAN_PHASES as usize],
}
fn tuning() -> &'static Balance {
    static DATA: OnceLock<Balance> = OnceLock::new();
    DATA.get_or_init(|| {
        let b: Balance = serde_json::from_str(include_str!("../../../web/balance.json")).expect("balance catalog");
        assert_eq!((b.upgrades[0].materials, b.upgrades[0].coins), (1, 0));
        assert!(b.upgrades.windows(2).all(|w| w[1].materials > w[0].materials && w[1].coins > w[0].coins));
        assert!(b.rod_quality.windows(2).all(|w| w[0] <= w[1]) && b.rod_quality[4] <= 150);
        assert!(b.shoal_weight_step >= 100 && b.regional_weight_bonus <= 10);
        assert!(b.leviathan_pulls.iter().all(|&v| v > 0));
        b
    })
}
pub fn upgrade(level: u8) -> Option<&'static Upgrade> {
    tuning().upgrades.get(level as usize)
}
pub fn rod_pulls(blank: u8, quality: u16) -> u32 {
    if quality == 0 { return 0; }
    tuning().rod_quality[..=usize::from(blank.min(4))].iter().filter(|&&q| quality >= q).count() as u32
}
pub fn open_pulls(weight: u32) -> u32 {
    3 + weight.saturating_sub(10) / tuning().shoal_weight_step
}
pub fn regional_pulls(base: u32, min: u32, max: u32, weight: u32) -> u32 {
    let span = u64::from(max.saturating_sub(min)) + 1;
    let offset = u64::from(weight.clamp(min, max) - min);
    base + (offset * u64::from(tuning().regional_weight_bonus + 1) / span) as u32
}
pub const LEVIATHAN_PHASES:u8=5;
pub fn leviathan_pulls(phase: u8) -> u32 {
    tuning().leviathan_pulls[phase as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pricing_quality_and_weight_progression() {
        assert_eq!((upgrade(0).unwrap().materials, upgrade(0).unwrap().coins), (1, 0));
        assert_eq!((upgrade(3).unwrap().materials, upgrade(3).unwrap().coins), (14, 350));
        assert!(upgrade(4).is_none());
        for level in 0..5 {
            assert_eq!(rod_pulls(level, 0), 0);
            assert_eq!(rod_pulls(level, 150), u32::from(level) + 1);
        }
        assert_eq!(rod_pulls(4, 99), 3);
        assert_eq!(rod_pulls(4, 100), 4);
        assert_eq!(rod_pulls(4, 114), 4);
        assert_eq!(rod_pulls(4, 115), 5);
        assert_eq!(open_pulls(10), 3);
        assert_eq!(open_pulls(409), 3);
        assert_eq!(open_pulls(4009), 12);
        assert_eq!(regional_pulls(12, 1450, 3900, 1450), 12);
        assert_eq!(regional_pulls(12, 1450, 3900, 3900), 14);
        assert_eq!((0..LEVIATHAN_PHASES).map(leviathan_pulls).sum::<u32>(), 180);
    }
}
