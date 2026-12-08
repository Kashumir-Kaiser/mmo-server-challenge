//! Account-scoped fishing cultivation. Only completed encounters mutate it.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Rank {
    id: u8,
    xp: u32,
    weight: u32,
}
#[derive(Deserialize)]
struct Catalog {
    ranks: [Rank; 9],
    species_xp: [u32; crate::species::COUNT],
    weight_step: u32,
    weight_bonus_cap: u32,
    first_discovery_pct: u32,
    minimum_share_pct: u32,
}
fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| {
        let c: Catalog = serde_json::from_str(include_str!("../../../web/progression.json")).expect("progression catalog");
        assert_eq!((c.ranks[0].xp,c.ranks[0].weight),(0,0));
        for (i,r) in c.ranks.iter().enumerate() { assert_eq!(usize::from(r.id), i); }
        assert!(c.ranks.windows(2).all(|w| w[0].xp < w[1].xp && w[0].weight < w[1].weight));
        assert!(c.species_xp.iter().all(|&v| v > 0 && v <= 10_000));
        assert!(c.weight_step > 0 && c.weight_bonus_cap <= 100 && c.first_discovery_pct <= 100);
        assert!((1..=100).contains(&c.minimum_share_pct));
        c
    })
}

#[derive(Default, Debug, Serialize)]
pub struct Record {
    pub xp: u32,
    pub rank: u8,
    pub catches: u32,
    pub shares: u32,
    pub best: u32,
    pub crew_best: u32,
}
#[derive(Clone, Copy)]
pub struct Credit {
    pub species: u8,
    pub weight: u32,
    pub role: u8,
    pub score: u32,
    pub total: u64,
    pub won: bool,
    pub owner_won: bool,
    pub discovery: bool,
}
pub fn reward(e: Credit) -> u32 {
    let c = catalog();
    let Some(base) = e.species.checked_sub(1).and_then(|i| c.species_xp.get(i as usize)) else { return 0; };
    // The owner's starting ten points are not a verified hit. The remaining
    // positive score comes exclusively from successful server-verified checks.
    if e.score <= (if e.role == 1 { 10 } else { 0 }) || e.total == 0 { return 0; }
    if !e.won && u64::from(e.score) * 100 < e.total.saturating_mul(u64::from(c.minimum_share_pct)) { return 0; }
    let base = *base + (e.weight / c.weight_step).min(c.weight_bonus_cap);
    if e.won {
        return base + if e.discovery { base * c.first_discovery_pct / 100 } else { 0 };
    }
    let share_pct = (u64::from(e.score) * 100 / e.total).min(100) as u32;
    // 23–80% for meaningful surviving non-winners. Losing rivals can earn
    // training XP, but only a winner or an invited successful crew gets records.
    (base * (20 + 60 * share_pct / 100) / 100).max(1)
}
impl Record {
    pub fn credit(&mut self, e: Credit) -> u32 {
        let earned = reward(e);
        if earned == 0 { return 0; }
        let old = self.xp;
        self.xp = self.xp.saturating_add(earned);
        if e.won {
            self.catches = self.catches.saturating_add(1);
            self.best = self.best.max(e.weight);
        } else {
            self.shares = self.shares.saturating_add(1);
            if e.role == 2 && e.owner_won { self.crew_best = self.crew_best.max(e.weight); }
        }
        self.xp - old
    }
    pub fn breakthrough(&mut self, requested: u8) -> Result<(), &'static str> {
        if requested != self.rank.saturating_add(1) { return Err("Choose your next rank only."); }
        let Some(next) = catalog().ranks.get(requested as usize) else { return Err("Highest rank reached."); };
        if self.xp < next.xp { return Err("Earn more fishing experience first."); }
        if self.best.max(self.crew_best) < next.weight { return Err("Land or help land a heavier catch first."); }
        self.rank = requested;
        Ok(())
    }
    #[cfg(feature="devtools")]
    pub fn dev_everything() -> Self {
        let last = catalog().ranks.last().unwrap();
        Self { xp: last.xp, rank: last.id, catches: crate::species::COUNT as u32, shares: 0, best: last.weight, crew_best: 0 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Credit { Credit { species:1, weight:200, role:1, score:110, total:110, won:true, owner_won:true, discovery:false } }
    #[test]
    fn credit_is_bounded_and_requires_real_contribution() {
        let e=sample();
        assert_eq!(reward(e),9);
        assert_eq!(reward(Credit{discovery:true,..e}),13);
        assert_eq!(reward(Credit{score:10,..e}),0);
        assert_eq!(reward(Credit{species:255,..e}),0);
        assert_eq!(reward(Credit{role:2,won:false,score:4,total:100,..e}),0);
        assert_eq!(reward(Credit{role:2,won:false,score:50,total:100,..e}),4);
        assert!(reward(Credit{species:17,weight:1_000_000,..e})>reward(Credit{species:18,weight:10_000,..e}));
        assert_eq!(reward(Credit{weight:u32::MAX,..e}),20);
    }
    #[test]
    fn ranks_require_both_conditions_and_cannot_skip() {
        let mut p=Record::default();
        assert!(p.breakthrough(1).is_err());
        p.xp=250;p.best=99;
        assert!(p.breakthrough(1).is_err());
        p.credit(Credit{role:3,won:false,score:50,total:100,weight:1000,..sample()});
        assert_eq!(p.crew_best,0);assert!(p.breakthrough(1).is_err());
        p.credit(Credit{role:2,won:false,score:50,total:100,weight:350,..sample()});
        assert_eq!(p.crew_best,350);
        assert!(p.breakthrough(2).is_err());
        assert!(p.breakthrough(1).is_ok());
        assert!(p.breakthrough(1).is_err());
        assert!(p.breakthrough(2).is_ok());
        assert_eq!(p.rank,2);
        assert_eq!(p.catches,0);assert_eq!(p.shares,2);
    }
}
