//! Stable subject phases and cache-friendly visibility snapshots.
use crate::{game::Player, kernels::{Dispatch, LANES}};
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

#[derive(Clone, Copy, Debug)]
enum GridSort {
    Comparison,
    Radix,
}

impl Default for GridSort {
    fn default() -> Self {
        match std::env::var("TIDE_GRID_SORT").as_deref().unwrap_or("comparison") {
            "comparison" => Self::Comparison,
            "radix" => Self::Radix,
            value => panic!("unknown TIDE_GRID_SORT={value}; use comparison or radix"),
        }
    }
}

// The key range is 0..640000 (< 2^20). Two stable 10-bit passes are
// sufficient; only 1024 counters rather than the whole cell key space.
fn radix_pass(src: &[Record], dst: &mut [Record], shift: u32) {
    let mut offsets = [0usize; 1024];
    for p in src { offsets[((p.key >> shift) & 1023) as usize] += 1; }
    let mut at = 0;
    for n in &mut offsets { let count = *n; *n = at; at += count; }
    for p in src {
        let i = ((p.key >> shift) & 1023) as usize;
        dst[offsets[i]] = *p;
        offsets[i] += 1;
    }
}

fn radix_sort(records: &mut [Record], scratch: &mut Vec<Record>) {
    if records.len() < 2 { return; }
    debug_assert!(records.iter().all(|p| p.key < 1 << 20));
    scratch.resize(records.len(), records[0]);
    radix_pass(records, scratch, 0);
    radix_pass(scratch, records, 10);
}

#[derive(Clone, Copy, Debug)]
enum GridLookup { Binary, Direct }
impl Default for GridLookup {
    fn default() -> Self {
        match std::env::var("TIDE_GRID_LOOKUP").as_deref().unwrap_or("direct") {
            "binary" => Self::Binary,
            "direct" => Self::Direct,
            value => panic!("unknown TIDE_GRID_LOOKUP={value}; use binary or direct"),
        }
    }
}

// Prefix offsets only across the occupied column span of each nonempty row.
// Empty rows need no offsets; dense hotspot rows need only their local span.
// This bounds storage to (SIDE+1)*PHASES*SIDE entries, not per viewer.
#[derive(Clone, Copy, Default)]
struct RowLookup {
    first: usize,
    span: usize,
    offset: usize,
}

#[derive(Default)]
struct CellLookup {
    rows: Vec<RowLookup>,
    offsets: Vec<usize>,
}

impl CellLookup {
    fn rebuild(&mut self, keys: &[u32], rows: &[usize]) {
        self.rows.clear();
        self.offsets.clear();
        for (row, pair) in rows.windows(2).enumerate() {
            let (start, end) = (pair[0], pair[1]);
            let offset = self.offsets.len();
            if start == end {
                self.rows.push(RowLookup { first: 0, span: 0, offset });
                continue;
            }
            let row_key = row * SIDE;
            let first = keys[start] as usize - row_key;
            let stop = keys[end - 1] as usize - row_key + 1;
            let mut at = start;
            for col in first..=stop {
                while at < end && (keys[at] as usize) < row_key + col { at += 1; }
                self.offsets.push(at);
            }
            self.rows.push(RowLookup { first, span: stop - first, offset });
        }
    }

    #[inline]
    fn range(&self, rows: &[usize], row: usize, lo: usize, hi: usize) -> (usize, usize) {
        let r = self.rows[row];
        if r.span == 0 { return (rows[row], rows[row]); }
        let a = r.offset + lo.saturating_sub(r.first).min(r.span);
        let b = r.offset + (hi + 1).saturating_sub(r.first).min(r.span);
        (self.offsets[a], self.offsets[b])
    }
}

#[inline]
fn binary_range(keys: &[u32], rows: &[usize], row: usize, lo: usize, hi: usize) -> (usize, usize) {
    let start = rows[row];
    let keys = &keys[start..rows[row + 1]];
    let lo = (row * SIDE + lo) as u32;
    let hi = (row * SIDE + hi) as u32;
    (start + keys.partition_point(|&key| key < lo),
     start + keys.partition_point(|&key| key <= hi))
}

#[derive(Default)]
pub struct Grid {
    // Sort scratch (cold to the viewer scan).
    records: Vec<Record>,
    radix_scratch: Vec<Record>,
    sort: GridSort,
    lookup: GridLookup,
    cells: CellLookup,
    kernel: Dispatch,
    keys: Vec<u32>,
    xs: Vec<f32>,
    ys: Vec<f32>,
    ids: Vec<u32>,
    slots: Vec<usize>,
    pub wire: Vec<[u8; 13]>,
    rows: Vec<usize>,
}
impl Grid {
    pub fn configuration(&self) -> (&'static str, &'static str, &'static str) {
        (self.kernel.name(), match self.sort {
            GridSort::Comparison => "comparison",
            GridSort::Radix => "radix",
        }, match self.lookup {
            GridLookup::Binary => "binary",
            GridLookup::Direct => "direct",
        })
    }

    #[inline]
    fn range(&self, row: usize, lo: usize, hi: usize) -> (usize, usize) {
        match self.lookup {
            GridLookup::Binary => binary_range(&self.keys, &self.rows, row, lo, hi),
            GridLookup::Direct => self.cells.range(&self.rows, row, lo, hi),
        }
    }

    pub fn rebuild(&mut self, players: &[Option<Player>]) {
        self.records.clear();
        for (slot, p) in players.iter().enumerate().filter_map(|(i,p)| Some((i,p.as_ref()?))) {
            let row = (p.id % PHASES as u32) * SIDE as u32 + cell(p.y);
            self.records.push(Record {
                key: row * SIDE as u32 + cell(p.x), slot, id: p.id,
                x: p.x, y: p.y, flags: p.flags(),
            });
        }
        match self.sort {
            GridSort::Comparison => self.records.par_sort_unstable_by_key(|p| p.key),
            GridSort::Radix => radix_sort(&mut self.records, &mut self.radix_scratch),
        }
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
        if matches!(self.lookup, GridLookup::Direct) {
            self.cells.rebuild(&self.keys, &self.rows);
        }
    }
}

fn cell(v: f32) -> u32 {
    ((v / 25.) as u32).min(SIDE as u32 - 1)
}

// One set is owned by exactly one stable subject phase. Dividing an ID by
// four is injective *within that phase*. High IDs use the exact original ID
// in the sparse set; no wrapping or slot reuse aliases a player.
#[derive(Default)]
struct Membership {
    bits: Vec<u64>,
    active_words: Vec<u16>,
    sparse: HashSet<u32>,
}
impl Membership {
    #[inline]
    fn dense_location(id: u32) -> (usize, u64) {
        let local = id as usize / PHASES;
        (local / 64, 1u64 << (local % 64))
    }

    #[inline]
    fn contains(&self, id: u32) -> bool {
        if id >= DENSE_IDS { return self.sparse.contains(&id); }
        let (word, bit) = Self::dense_location(id);
        self.bits.get(word).is_some_and(|v| v & bit != 0)
    }

    // Returns true only when the ID was not already known. A word is appended
    // to active_words exactly once between clears, when its first bit is set.
    #[inline]
    fn insert(&mut self, id: u32) -> bool {
        if id >= DENSE_IDS { return self.sparse.insert(id); }
        let (word, bit) = Self::dense_location(id);
        if word >= self.bits.len() { self.bits.resize(word + 1, 0); }
        let old = self.bits[word];
        if old & bit != 0 { return false; }
        if old == 0 { self.active_words.push(word as u16); }
        self.bits[word] = old | bit;
        true
    }

    fn clear(&mut self) {
        for &word in &self.active_words { self.bits[word as usize] = 0; }
        self.active_words.clear();
        self.sparse.clear();
    }

    // One AND-NOT per occupied word, then enumerate only actual departures.
    // Neither the old set nor the next set is modified during this operation.
    fn departures(&self, next: &Self, phase: usize, out: &mut Vec<u32>) {
        for &word in &self.active_words {
            let word = word as usize;
            let mut left = self.bits[word] & !next.bits.get(word).copied().unwrap_or(0);
            while left != 0 {
                let bit = left.trailing_zeros() as usize;
                left &= left - 1;
                out.push(((word * 64 + bit) * PHASES + phase) as u32);
            }
        }
        out.extend(self.sparse.difference(&next.sparse).copied());
    }
}

#[derive(Default)]
pub struct View {
    known: [Membership; PHASES],
    due_next: Membership,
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
            let radius_sq = radius * radius;
            let lo = cell(p.x - radius) as usize;
            let hi = cell(p.x + radius) as usize;
            let known = &mut self.known[phase];
            for y in cell(p.y - radius)..=cell(p.y + radius) {
                let row = phase * SIDE + y as usize;
                let (a, b) = grid.range(row, lo, hi);
                candidates += b - a;
                // The range kernel knows only contiguous coordinate arrays.
                // Enumeration preserves grid order and thus the wire runs.
                for base in (a..b).step_by(LANES) {
                    let end_at = (base + LANES).min(b);
                    let (mut outer, entry) = grid.kernel.masks(
                        &grid.xs[base..end_at], &grid.ys[base..end_at],
                        p.x, p.y, radius_sq,
                    );
                    while outer != 0 {
                        let lane = outer.trailing_zeros() as usize;
                        let bit = 1u16 << lane;
                        outer &= outer - 1;
                        let i = base + lane;
                        let id = grid.ids[i];
                        if id == p.id { continue; }
                        let fresh = if is_due {
                            let fresh = !known.contains(id);
                            if fresh && entry & bit == 0 { continue; }
                            self.due_next.insert(id);
                            fresh
                        } else {
                            // Near candidates are always inside the entry radius.
                            known.insert(id)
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
        self.known[due].departures(&self.due_next, due, &mut self.left);
        std::mem::swap(&mut self.known[due], &mut self.due_next);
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

    fn random_records(n: usize, crowded: bool) -> Vec<Record> {
        let mut rng = tide::rng::SplitMix64(42);
        (0..n).map(|slot| {
            let phase = (slot % 4) as u32;
            let (x,y) = if crowded {
                (190 + rng.below(21), 190 + rng.below(21))
            } else {
                (rng.below(400), rng.below(400))
            };
            Record { key: (phase * 400 + y) * 400 + x, slot, id: slot as u32 + 1,
                x: x as f32 * 25., y: y as f32 * 25., flags: phase as u8 }
        }).collect()
    }

    #[test]
    fn radix_preserves_records_and_orders_all_keys() {
        let mut scratch = Vec::new();
        for n in [0, 1, 2, 16, 1000, 16384] {
            for crowded in [false,true] {
                let mut records = random_records(n,crowded);
                if n >= 2 { records[0].key = 639999; records[1].key = 0; }
                let mut expected = records.clone();
                expected.sort_by_key(|p| p.key); // stable tie order
                radix_sort(&mut records, &mut scratch);
                for (a,b) in records.iter().zip(&expected) {
                    assert_eq!((a.key,a.slot,a.id,a.x.to_bits(),a.y.to_bits(),a.flags),
                        (b.key,b.slot,b.id,b.x.to_bits(),b.y.to_bits(),b.flags));
                }
                assert_eq!(records.len(), expected.len());
            }
        }
    }

    #[test]
    #[ignore = "microbenchmark; run with --ignored --nocapture"]
    fn benchmark_grid_sort() {
        use std::{hint::black_box,time::Instant};
        for n in [2000, 10000, 20000, 50000] {
            for crowded in [false, true] {
                let initial = random_records(n,crowded);
                let mut records = initial.clone();
                let mut scratch = initial.clone();
                for radix in [false,true,true,false] {
                    let start = Instant::now();
                    for _ in 0..100 {
                        records.copy_from_slice(&initial);
                        if radix { radix_sort(&mut records, &mut scratch); }
                        else { records.par_sort_unstable_by_key(|p| p.key); }
                        black_box(&records);
                    }
                    assert!(records.windows(2).all(|w| w[0].key <= w[1].key));
                    eprintln!("grid_sort radix={radix} crowded={crowded} n={n} us/rebuild={:.2}",
                        start.elapsed().as_secs_f64()*1e6/100.);
                }
            }
        }
    }

    #[test]
    fn phase_membership_matches_sets_and_departures() {
        let mut rng = tide::rng::SplitMix64(17);
        for phase in 0..PHASES {
            let mut old = Membership::default();
            let mut next = Membership::default();
            let mut reference = HashSet::new();
            for tick in 0..100 {
                next.clear();
                let mut expected = HashSet::new();
                for _ in 0..1000 {
                    let local = match rng.below(4) {
                        0 => rng.below(100),
                        1 => DENSE_IDS / 4 - 64 + rng.below(128),
                        2 => rng.below(DENSE_IDS / 4),
                        _ => (u32::MAX / 4) - rng.below(100),
                    };
                    let id = local * PHASES as u32 + phase as u32;
                    assert_eq!(old.contains(id), reference.contains(&id));
                    assert_eq!(next.insert(id), expected.insert(id));
                }
                let mut left = Vec::new();
                old.departures(&next, phase, &mut left);
                let actual: HashSet<_> = left.iter().copied().collect();
                assert_eq!(actual.len(), left.len(), "duplicate departures");
                assert_eq!(actual, reference.difference(&expected).copied().collect(),
                    "phase={phase}, tick={tick}");
                std::mem::swap(&mut old, &mut next);
                reference = expected;
                assert!(old.bits.len() <= DENSE_IDS as usize / PHASES / 64);
                assert!(old.active_words.len() <= old.bits.len());
            }
        }
    }

    #[test]
    fn cell_prefix_ranges_match_binary_search() {
        let mut rng = tide::rng::SplitMix64(23);
        let mut lookup = CellLookup::default();
        for n in [0, 1, 500, 16384] {
            for crowded in [false, true] {
                let mut records = random_records(n, crowded);
                if n >= 2 { records[0].key = 0; records[1].key = 639999; }
                records.sort_by_key(|p| p.key);
                let keys: Vec<_> = records.iter().map(|p| p.key).collect();
                let rows: Vec<_> = (0..=PHASES * SIDE)
                    .map(|row| keys.partition_point(|&k| k < (row * SIDE) as u32)).collect();
                lookup.rebuild(&keys, &rows);
                assert!(lookup.offsets.len() <= PHASES * SIDE * (SIDE + 1));
                for row in 0..PHASES * SIDE {
                    for (lo, hi) in [(0,0), (399,399), (0,399), (199,200), (49,50)] {
                        assert_eq!(lookup.range(&rows,row,lo,hi),
                            binary_range(&keys,&rows,row,lo,hi));
                    }
                    for _ in 0..40 {
                        let a = rng.below(SIDE as u32) as usize;
                        let b = rng.below(SIDE as u32) as usize;
                        let (lo,hi) = (a.min(b),a.max(b));
                        assert_eq!(lookup.range(&rows,row,lo,hi),
                            binary_range(&keys,&rows,row,lo,hi),
                            "n={n} crowded={crowded} row={row} lo={lo} hi={hi}");
                    }
                }
            }
        }
    }
}
