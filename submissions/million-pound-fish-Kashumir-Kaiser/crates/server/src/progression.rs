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
pub struct AttributeRules {
    pub points_per_rank:u8,
    pub cap:u8,
    strength_step:u8,
    strength_quality:u16,
    control_pct:u32,
    endurance_step:u8,
    focus_start:u8,
    focus_regen_step:u8,
    luck_pct:u32,
}
#[derive(Deserialize)]
struct Catalog {
    ranks: [Rank; 9],
    species_xp: [u32; crate::species::COUNT],
    weight_step: u32,
    weight_bonus_cap: u32,
    first_discovery_pct: u32,
    minimum_share_pct: u32,
    attributes: AttributeRules,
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
        let a=&c.attributes;
        assert!(a.points_per_rank>0 && a.points_per_rank<=8 && a.cap>0 && a.cap<=16);
        assert!(a.strength_step>0 && a.endurance_step>0 && a.focus_regen_step>0 && a.strength_quality<=150);
        assert!(u32::from(a.cap)*a.control_pct<=100 && u32::from(a.cap)*a.luck_pct<=20);
        assert!(u16::from(a.cap)*u16::from(a.focus_start)<=40);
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
    pub attributes: [u8;5],
    pub build_revision: u32,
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
    pub fn points(&self) -> u16 {
        u16::from(self.rank) * u16::from(catalog().attributes.points_per_rank)
    }
    pub fn set_build(&mut self, revision:u32, attributes:[u8;5], can_refund:bool) -> Result<(), &'static str> {
        if revision!=self.build_revision { return Err("Build changed. Try again with the updated allocation."); }
        if attributes.iter().any(|&v|v>catalog().attributes.cap) ||
            attributes.iter().map(|&v|u16::from(v)).sum::<u16>()>self.points() {
            return Err("Not enough attribute points or attribute cap exceeded.");
        }
        if attributes.iter().zip(self.attributes).any(|(&new,old)|new<old) && !can_refund {
            return Err("Visit a village head or market to refund points.");
        }
        if attributes==self.attributes { return Err("Build is unchanged."); }
        let next=self.build_revision.checked_add(1).ok_or("Build revision limit reached.")?;
        self.attributes=attributes; self.build_revision=next;
        Ok(())
    }
    pub fn strength_pulls(&self, quality:u16)->u32 {
        let a=&catalog().attributes;
        if quality>=a.strength_quality && quality>0 { u32::from(self.attributes[0]/a.strength_step) } else { 0 }
    }
    pub fn control_pct(&self)->u32 { u32::from(self.attributes[1])*catalog().attributes.control_pct }
    pub fn line_limit(&self,line:u8)->u8 { 3+line+self.attributes[2]/catalog().attributes.endurance_step }
    pub fn starting_focus(&self)->u8 { crate::skills::START_FOCUS.saturating_add(self.attributes[3].saturating_mul(catalog().attributes.focus_start)).min(crate::skills::MAX_FOCUS) }
    pub fn extra_focus(&self)->u8 { self.attributes[3]/catalog().attributes.focus_regen_step }
    pub fn rare_bonus(&self)->u32 { u32::from(self.attributes[4])*catalog().attributes.luck_pct }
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
        Self { xp: last.xp, rank: last.id, catches: crate::species::COUNT as u32, shares: 0, best: last.weight, ..Self::default() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Credit { Credit { species:1, weight:200, role:1, score:110, total:110, won:true, owner_won:true, discovery:false } }
    #[test]
    fn allocation_budget_replay_refund_and_effects() {
        let mut p=Record::default();
        assert!(p.set_build(0,[1,0,0,0,0],true).is_err());
        p.rank=8;assert_eq!(p.points(),24);
        assert!(p.set_build(0,[9,0,0,0,0],true).is_err());
        assert!(p.set_build(0,[8,8,8,1,0],true).is_err());
        p.set_build(0,[8,8,8,0,0],false).unwrap();
        assert_eq!(p.strength_pulls(109),0);assert_eq!(p.strength_pulls(110),2);
        assert_eq!(p.control_pct(),24);assert_eq!(p.line_limit(4),9);
        assert!(p.set_build(0,[8,8,8,0,0],true).is_err());
        assert!(p.set_build(1,[0,0,0,8,8],false).is_err());
        p.set_build(1,[0,0,0,8,8],true).unwrap();
        assert_eq!(p.starting_focus(),84);assert_eq!(p.extra_focus(),4);assert_eq!(p.rare_bonus(),8);
        assert_eq!(p.line_limit(4),7);assert_eq!(p.strength_pulls(150),0);
        assert_eq!(p.build_revision,2);
    }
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
