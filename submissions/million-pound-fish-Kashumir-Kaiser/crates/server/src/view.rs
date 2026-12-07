//! Stable subject phases and cache-friendly visibility snapshots.
use crate::{game::Player, kernels::{candidate_masks, LANES}};
use rayon::prelude::*;
use std::collections::HashSet;
use tide::proto::*;

const SIDE: usize = 400;
const PHASES: usize = 4;
// Cap the dense allocation independently of lifetime connection count.
// Higher stable IDs use the sparse fallback; IDs are never aliased to slots.
const DENSE_IDS: u32 = 65_536;

#[derive(Clone, Copy)]
struct Record {
    key: u32,
    slot: usize,
    id: u32,
    x: f32,
    y: f32,
    flags: u8,
}

#[derive(Default)]
pub struct Grid {
    // Sort scratch (cold to the viewer scan).
    records: Vec<Record>,
    keys: Vec<u32>,
    xs: Vec<f32>,
    ys: Vec<f32>,
    ids: Vec<u32>,
    slots: Vec<usize>,
    pub wire: Vec<[u8; 13]>,
    rows: Vec<usize>,
}
impl Grid {
    pub fn rebuild(&mut self, players: &[Option<Player>]) {
        self.records.clear();
        for (slot, p) in players.iter().enumerate().filter_map(|(i,p)| Some((i,p.as_ref()?))) {
            let row = (p.id % PHASES as u32) * SIDE as u32 + cell(p.y);
            self.records.push(Record {
                key: row * SIDE as u32 + cell(p.x), slot, id: p.id,
                x: p.x, y: p.y, flags: p.flags(),
            });
        }
        self.records.par_sort_unstable_by_key(|p| p.key);
        self.keys.clear();
        self.xs.clear();
        self.ys.clear();
        self.ids.clear();
        self.slots.clear();
        self.wire.clear();
        for p in &self.records {
            self.keys.push(p.key);
            self.xs.push(p.x);
            self.ys.push(p.y);
            self.ids.push(p.id);
            self.slots.push(p.slot);
            let mut wire = [0; 13];
            wire[..4].copy_from_slice(&p.id.to_le_bytes());
            wire[4..8].copy_from_slice(&p.x.to_le_bytes());
            wire[8..12].copy_from_slice(&p.y.to_le_bytes());
            wire[12] = p.flags;
            self.wire.push(wire);
        }
        self.rows.clear();
        let mut at = 0;
        for row in 0..=PHASES * SIDE {
            while at < self.keys.len() && self.keys[at] < (row * SIDE) as u32 {
                at += 1;
            }
            self.rows.push(at);
        }
    }
}

fn cell(v: f32) -> u32 {
    ((v / 25.) as u32).min(SIDE as u32 - 1)
}

#[derive(Default)]
struct Membership {
    bits: Vec<u64>,
    sparse: HashSet<u32>,
}
impl Membership {
    // Returns true only when the ID was not already known.
    fn insert(&mut self, id: u32) -> bool {
        if id >= DENSE_IDS {
            return self.sparse.insert(id);
        }
        let word = id as usize / 64;
        let bit = 1u64 << (id % 64);
        if word >= self.bits.len() {
            self.bits.resize(word + 1, 0);
        }
        let fresh = self.bits[word] & bit == 0;
        self.bits[word] |= bit;
        fresh
    }

    // Returns true only when this exact permanent ID was known.
    fn remove(&mut self, id: u32) -> bool {
        if id >= DENSE_IDS {
            return self.sparse.remove(&id);
        }
        let Some(word) = self.bits.get_mut(id as usize / 64) else { return false };
        let bit = 1u64 << (id % 64);
        let existed = *word & bit != 0;
        *word &= !bit;
        existed
    }
}

#[derive(Default)]
pub struct View {
    known: Membership,
    phases: [Vec<u32>; PHASES],
    due_next: Vec<u32>,
    left: Vec<u32>,
    pub events: Vec<u8>,
    pub runs: Vec<std::ops::Range<usize>>,
    pub tail: Vec<u8>,
}
impl View {
    pub fn build(
        &mut self,
        p: &Player,
        players: &[Option<Player>],
        grid: &Grid,
        tick: u32,
    ) -> usize {
        self.runs.clear();
        self.tail.clear();
        self.due_next.clear();
        self.left.clear();
        let mut candidates = 0;
        let due = tick as usize % PHASES;
        for phase in 0..PHASES {
            let is_due = phase == due;
            let radius: f32 = if is_due { 155. } else { 50. };
            for y in cell(p.y - radius)..=cell(p.y + radius) {
                let row = phase * SIDE + y as usize;
                let start = grid.rows[row];
                let keys = &grid.keys[start..grid.rows[row + 1]];
                let lo = (row * SIDE) as u32 + cell(p.x - radius);
                let hi = (row * SIDE) as u32 + cell(p.x + radius);
                let a = start + keys.partition_point(|&key| key < lo);
                let b = start + keys.partition_point(|&key| key <= hi);
                candidates += b - a;
                // The range kernel knows only contiguous coordinate arrays.
                // Enumeration preserves grid order and thus the wire runs.
                for base in (a..b).step_by(LANES) {
                    let end_at = (base + LANES).min(b);
                    let (mut outer, entry) = candidate_masks(
                        &grid.xs[base..end_at], &grid.ys[base..end_at],
                        p.x, p.y, radius * radius,
                    );
                    while outer != 0 {
                        let lane = outer.trailing_zeros() as usize;
                        let bit = 1u16 << lane;
                        outer &= outer - 1;
                        let i = base + lane;
                        let id = grid.ids[i];
                        if id == p.id { continue; }
                        let fresh = if is_due {
                            // Temporarily unmark accepted old IDs. Every ID is
                            // unique in the grid; anything still marked in the
                            // previous due list is absent from this snapshot.
                            let fresh = !self.known.remove(id);
                            if fresh && entry & bit == 0 { continue; }
                            self.due_next.push(id);
                            fresh
                        } else {
                            // Near candidates are always inside the entry radius.
                            let fresh = self.known.insert(id);
                            if fresh { self.phases[phase].push(id); }
                            fresh
                        };
                        if fresh {
                            let at = begin(&mut self.events, S_INFO);
                            self.events.u32(id).str(&players[grid.slots[i]].as_ref().unwrap().name);
                            end(&mut self.events, at);
                        }
                        if let Some(last) = self.runs.last_mut() {
                            if last.end == i {
                                last.end += 1;
                                continue;
                            }
                        }
                        self.runs.push(i..i + 1);
                    }
                }
            }
        }
        for &id in &self.phases[due] {
            if self.known.remove(id) { self.left.push(id); }
        }
        for &id in &self.due_next {
            self.known.insert(id);
        }
        std::mem::swap(&mut self.phases[due], &mut self.due_next);
        for ids in self.left.chunks(300) {
            let at = begin(&mut self.events, S_LEAVE);
            self.events.u32(tick).u16(ids.len() as u16);
            for id in ids { self.events.u32(*id); }
            end(&mut self.events, at);
        }
        let at = begin(&mut self.tail, S_TICK_END);
        self.tail.u32(tick).u32(p.seq).f32(p.x).f32(p.y).u8(p.flags()).u8(p.layer);
        end(&mut self.tail, at);
        candidates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership_matches_set_across_dense_and_sparse_boundaries() {
        let mut m = Membership::default();
        let mut reference = HashSet::new();
        let mut rng = tide::rng::SplitMix64(17);
        for _ in 0..100_000 {
            let id = match rng.below(4) {
                0 => rng.below(100) as u32,
                1 => DENSE_IDS - 64 + rng.below(128) as u32,
                2 => rng.below(DENSE_IDS as u64) as u32,
                _ => u32::MAX - rng.below(100) as u32,
            };
            if rng.below(2) == 0 {
                assert_eq!(m.insert(id), reference.insert(id));
            } else {
                assert_eq!(m.remove(id), reference.remove(&id));
            }
        }
        assert!(m.bits.len() <= DENSE_IDS as usize / 64);
    }
}
