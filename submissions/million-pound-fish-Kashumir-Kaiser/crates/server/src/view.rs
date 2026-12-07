//! Four stable subject phases. Only the due phase scans the far ring.
use crate::game::Player;
use rayon::prelude::*;
use std::collections::HashMap;
use tide::proto::*;

#[derive(Clone, Copy)]
pub struct Record {
    key: u32,
    slot: usize,
    id: u32,
    x: f32,
    y: f32,
    flags: u8,
}

#[derive(Default)]
pub struct Grid {
    records: Vec<Record>,
    pub wire: Vec<[u8; 13]>,
    rows: Vec<usize>,
}

impl Grid {
    pub fn rebuild(&mut self, players: &[Option<Player>]) {
        self.records.clear();
        for (slot, p) in players
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((i, p.as_ref()?)))
        {
            let row = (p.id % 4) * 400 + cell(p.y);
            self.records.push(Record {
                key: row * 400 + cell(p.x),
                slot,
                id: p.id,
                x: p.x,
                y: p.y,
                flags: p.flags(),
            });
        }
        self.records.par_sort_unstable_by_key(|p| p.key);
        self.wire.clear();
        self.wire.extend(self.records.iter().map(|p| {
            let mut wire = [0; 13];
            wire[..4].copy_from_slice(&p.id.to_le_bytes());
            wire[4..8].copy_from_slice(&p.x.to_le_bytes());
            wire[8..12].copy_from_slice(&p.y.to_le_bytes());
            wire[12] = p.flags;
            wire
        }));
        self.rows.clear();
        let mut at = 0;
        for row in 0..=1600 {
            while at < self.records.len() && self.records[at].key < row * 400 {
                at += 1
            }
            self.rows.push(at);
        }
    }
}

fn cell(v: f32) -> u32 {
    ((v / 25.) as u32).min(399)
}

#[derive(Default)]
pub struct View {
    known: [HashMap<u32, u32>; 4],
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
        let mut candidates = 0;
        let due = tick as usize % 4;
        for (phase, known) in self.known.iter_mut().enumerate() {
            let radius = if phase == due { 155. } else { 50. };
            for y in cell(p.y - radius)..=cell(p.y + radius) {
                let row = phase * 400 + y as usize;
                let start = grid.rows[row];
                let items = &grid.records[start..grid.rows[row + 1]];
                let lo = row as u32 * 400 + cell(p.x - radius);
                let hi = row as u32 * 400 + cell(p.x + radius);
                let a = items.partition_point(|r| r.key < lo);
                let b = items.partition_point(|r| r.key <= hi);
                candidates += b - a;
                for (off, r) in items[a..b].iter().enumerate() {
                    let d = (r.x - p.x).powi(2) + (r.y - p.y).powi(2);
                    if r.id == p.id || d > radius * radius {
                        continue;
                    }
                    match known.entry(r.id) {
                        std::collections::hash_map::Entry::Vacant(e) => {
                            if d > 150. * 150. {
                                continue;
                            }
                            e.insert(tick);
                            let i = begin(&mut self.events, S_INFO);
                            self.events
                                .u32(r.id)
                                .str(&players[r.slot].as_ref().unwrap().name);
                            end(&mut self.events, i);
                        }
                        std::collections::hash_map::Entry::Occupied(mut e) => {
                            *e.get_mut() = tick;
                        }
                    }
                    let i = start + a + off;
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
        let mut left = Vec::new();
        self.known[due].retain(|id, last| {
            if *last == tick {
                return true;
            }
            left.push(*id);
            false
        });
        for ids in left.chunks(300) {
            let i = begin(&mut self.events, S_LEAVE);
            self.events.u32(tick).u16(ids.len() as u16);
            for id in ids {
                self.events.u32(*id);
            }
            end(&mut self.events, i);
        }
        let i = begin(&mut self.tail, S_TICK_END);
        self.tail
            .u32(tick)
            .u32(p.seq)
            .f32(p.x)
            .f32(p.y)
            .u8(p.flags())
            .u8(p.layer);
        end(&mut self.tail, i);
        candidates
    }
}
