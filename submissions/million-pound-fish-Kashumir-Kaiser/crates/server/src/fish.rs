//! Event-driven fishing. Only active rounds have deadlines; commissions settle on claim.
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::Read,
};
use tide::rng::SplitMix64;

#[derive(Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub layer: u8,
    pub still: bool,
}
impl Place {
    fn near(self, other: Self) -> bool {
        self.layer == other.layer && (self.x - other.x).hypot(self.y - other.y) <= 40.
    }
    fn village_head(self) -> bool {
        self.layer == 0 && ((self.x % 1250.) - 537.5).hypot((self.y % 1250.) - 687.5) <= 44.
    }
    fn shop(self) -> bool {
        self.layer == 0 && ((self.x % 1250.) - 812.5).hypot((self.y % 1250.) - 587.5) <= 39.
    }
    pub fn captain(self) -> bool {
        self.layer == 0 && ((self.x % 1250.) - 887.5).hypot((self.y % 1250.) - 612.5) <= 26.
    }
    fn dock(self) -> bool {
        (775.0..925.0).contains(&(self.x % 1250.)) && (600.0..625.0).contains(&(self.y % 1250.))
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Action {
    Resume { token: Option<String> },
    Cast,
    Invite { target: u32 },
    Join { target: u32 },
    Leave,
    Check { round: u64, log: Vec<[u16; 2]> },
    Travel,
    FirstFish { turn_in: bool },
    Bag { page: usize },
    Sell,
    Harvest,
    Craft { part: String },
    Claim,
}
pub fn command(bytes: &[u8]) -> Option<Action> {
    serde_json::from_slice(bytes).ok()
}
impl Action {
    pub fn target(&self) -> Option<u32> {
        match self {
            Self::Invite { target } | Self::Join { target } => Some(*target),
            _ => None,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum FirstFish {
    #[default]
    Available,
    Active,
    Ready,
    Complete,
}

#[derive(Default)]
struct Gear {
    cash: u64,
    material: u32,
    blank: u8,
    line: u8,
    bag: Vec<(u32, u32)>,
    landed: bool,
    first_fish: FirstFish,
    craft: Option<(bool, u32)>,
    check_order: [u8; 4],
    check_cursor: usize,
    last_check: Option<u8>,
}
struct Member {
    id: u32,
    role: u8,
    score: u32,
    answer: Option<(u16, u16)>,
    breaks: u8,
}
struct Fight {
    owner: u32,
    place: Place,
    members: Vec<Member>,
    invites: HashSet<u32>,
    departed: HashSet<u32>,
    weight: u32,
    value: u32,
    remaining: u32,
    round: u64,
    seed: u16,
    kind: u8,
    start: u32,
    end: u32,
    phase: u8,
}
// Layer-specific 64-unit bins: any neighbor within 40 units is in the
// 3x3 stencil. Retain the original hypot predicate at the boundary.
type CastCell = (u8, i32, i32);
#[derive(Default)]
struct CastIndex {
    cells: HashMap<CastCell, Vec<(u32, Place)>>,
}
impl CastIndex {
    #[inline]
    fn key(p: Place) -> CastCell {
        (p.layer, (p.x / 64.).floor() as i32, (p.y / 64.).floor() as i32)
    }
    fn occupied(&self, p: Place) -> bool {
        let (layer, x, y) = Self::key(p);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(bin) = self.cells.get(&(layer, x + dx, y + dy)) {
                    if bin.iter().any(|&(_, other)| p.near(other)) { return true; }
                }
            }
        }
        false
    }
    fn insert(&mut self, owner: u32, p: Place) {
        self.cells.entry(Self::key(p)).or_default().push((owner, p));
    }
    fn remove(&mut self, owner: u32, p: Place) {
        let key = Self::key(p);
        if let Some(bin) = self.cells.get_mut(&key) {
            if let Some(i) = bin.iter().position(|&(id, _)| id == owner) {
                bin.swap_remove(i);
            } else { debug_assert!(false, "missing indexed cast"); }
            if bin.is_empty() { self.cells.remove(&key); }
        } else { debug_assert!(false, "missing indexed cast bin"); }
    }
}

// At most five members. Equal durations retain original join order.
fn rank_members(members: &[Member]) -> [usize; 5] {
    let mut ranks = [0, 1, 2, 3, 4];
    for i in 1..members.len() {
        let index = ranks[i];
        let time = members[index].answer.map_or(u16::MAX, |a| a.0);
        let mut j = i;
        while j > 0 && members[ranks[j - 1]].answer.map_or(u16::MAX, |a| a.0) > time {
            ranks[j] = ranks[j - 1];
            j -= 1;
        }
        ranks[j] = index;
    }
    ranks
}

#[derive(Default)]
pub struct Fishery {
    fights: HashMap<u32, Fight>,
    casts: CastIndex,
    invited_by: HashMap<u32, HashSet<u32>>,
    pub roles: HashMap<u32, (u32, u8)>,
    pub changed: Vec<u32>,
    pub out: Vec<(u32, Vec<u8>)>,
    next_round: u64,
    deadlines: BTreeMap<(u32, u64), u32>,
    accounts: HashMap<String, Gear>,
    tokens: HashMap<u32, String>,
    online: HashSet<String>,
    waiting: HashSet<u32>,
    random: Option<std::fs::File>,
}

fn frame(msg: impl serde::Serialize) -> Vec<u8> {
    let mut out = Vec::with_capacity(128);
    let at = tide::proto::begin(&mut out, 0xb1);
    serde_json::to_writer(&mut out, &msg).unwrap();
    tide::proto::end(&mut out, at);
    out
}
// Per-account four-check shuffle bag. Kind 1 (Trace) is retired.
// Across catches and boss phases,
// each bag contains every kind once, with no adjacent repeat at refill.
fn shuffle_checks(rng: &mut SplitMix64, previous: Option<u8>) -> [u8; 4] {
    let mut order = [0, 2, 3, 4];
    for i in (1..4).rev() {
        order.swap(i, rng.below((i + 1) as u32) as usize);
    }
    if Some(order[0]) == previous {
        order.swap(0, 1 + rng.below(3) as usize);
    }
    order
}
impl Gear {
    fn next_check(&mut self, rng: &mut SplitMix64) -> u8 {
        if self.check_cursor == 0 {
            self.check_order = shuffle_checks(rng, self.last_check);
        }
        let kind = self.check_order[self.check_cursor];
        self.check_cursor = (self.check_cursor + 1) % 4;
        self.last_check = Some(kind);
        kind
    }
}
// Recall opens 300 ms after the pattern is concealed at tick 20.
const MEMORY_INPUT_TICK: u16 = 26;
fn check_limit(kind: u8) -> u16 {
    if kind == 3 { 220 } else { 120 }
}
// Solvable 4x4 boards. Two cut indices split a Hamiltonian route into
// three disjoint paths. The seed selects a board and a dihedral symmetry.
// Only endpoints matter to validation; any legal full solution is accepted.
const FLOW_TEMPLATES: [[u8; 18]; 12] = [
    [5, 11, 0, 1, 2, 3, 7, 6, 10, 11, 15, 14, 13, 12, 8, 9, 5, 4],
    [5, 11, 0, 4, 5, 1, 2, 3, 7, 6, 10, 11, 15, 14, 13, 9, 8, 12],
    [6, 11, 0, 4, 8, 12, 13, 14, 15, 11, 7, 6, 10, 9, 5, 1, 2, 3],
    [4, 10, 1, 0, 4, 8, 12, 13, 14, 15, 11, 7, 3, 2, 6, 10, 9, 5],
    [4, 9, 2, 3, 7, 11, 15, 14, 10, 6, 5, 1, 0, 4, 8, 12, 13, 9],
    [5, 11, 3, 2, 1, 0, 4, 8, 12, 13, 9, 5, 6, 7, 11, 15, 14, 10],
    [4, 9, 3, 7, 11, 15, 14, 10, 6, 5, 9, 13, 12, 8, 4, 0, 1, 2],
    [4, 9, 4, 8, 12, 13, 14, 15, 11, 7, 3, 2, 6, 10, 9, 5, 1, 0],
    [5, 10, 6, 5, 9, 13, 12, 8, 4, 0, 1, 2, 3, 7, 11, 10, 14, 15],
    [4, 10, 8, 12, 13, 14, 15, 11, 7, 6, 10, 9, 5, 4, 0, 1, 2, 3],
    [4, 9, 11, 15, 14, 13, 12, 8, 4, 5, 9, 10, 6, 7, 3, 2, 1, 0],
    [4, 10, 14, 15, 11, 7, 3, 2, 1, 0, 4, 5, 6, 10, 9, 13, 12, 8],
];
// There are exactly 12 templates x 8 symmetries. Precompute the board's
// endpoint colors and opposite endpoints at compile time (~3 KiB).
// No runtime transform, scan of endpoint pairs or division for adjacency.
const FLOW_COUNT: usize = FLOW_TEMPLATES.len() * 8;
#[derive(Clone, Copy)]
struct FlowBoard {
    color: [u8;16],
    target: [u8;16],
}
const fn transform_cell(cell: u8, symmetry: usize) -> u8 {
    let mut x = cell % 4;
    let mut y = cell / 4;
    if symmetry & 4 != 0 { x = 3 - x; }
    let mut i = 0;
    while i < (symmetry & 3) {
        let old_x = x;
        x = 3 - y;
        y = old_x;
        i += 1;
    }
    y * 4 + x
}
const fn flow_boards() -> [FlowBoard; FLOW_COUNT] {
    let empty = FlowBoard { color: [3;16], target: [0;16] };
    let mut boards = [empty; FLOW_COUNT];
    let mut n = 0;
    while n < FLOW_COUNT {
        let t = FLOW_TEMPLATES[n % FLOW_TEMPLATES.len()];
        let symmetry = n / FLOW_TEMPLATES.len();
        let a = t[0] as usize;
        let b = t[1] as usize;
        let pairs = [[t[2],t[a+1]],[t[a+2],t[b+1]],[t[b+2],t[17]]];
        let mut c = 0;
        while c < 3 {
            let p = transform_cell(pairs[c][0],symmetry) as usize;
            let q = transform_cell(pairs[c][1],symmetry) as usize;
            boards[n].color[p] = c as u8;
            boards[n].color[q] = c as u8;
            boards[n].target[p] = q as u8;
            boards[n].target[q] = p as u8;
            c += 1;
        }
        n += 1;
    }
    boards
}
const FLOW_BOARDS: [FlowBoard; FLOW_COUNT] = flow_boards();

const fn neighbor_masks() -> [u16;16] {
    let mut masks = [0u16;16];
    let mut c = 0usize;
    while c < 16 {
        if c % 4 != 0 { masks[c] |= 1 << (c - 1); }
        if c % 4 != 3 { masks[c] |= 1 << (c + 1); }
        if c >= 4 { masks[c] |= 1 << (c - 4); }
        if c < 12 { masks[c] |= 1 << (c + 4); }
        c += 1;
    }
    masks
}
const NEIGHBORS: [u16;16] = neighbor_masks();

fn flow_valid(seed: u16, log: &[[u16; 2]]) -> bool {
    if log.len() != 16 { return false; }
    let board = &FLOW_BOARDS[seed as usize % FLOW_COUNT];
    let mut seen = 0u16;
    let mut color = 3u8; // no active path
    let mut target = 0u16;
    let mut prev = 0usize;
    let mut done = 0u8;
    for &[_, cell] in log {
        if cell >= 16 { return false; }
        let bit = 1u16 << cell;
        if seen & bit != 0 { return false; }
        seen |= bit;
        let endpoint = board.color[cell as usize];
        if color != 3 {
            if NEIGHBORS[prev] & bit == 0 { return false; }
            if cell == target {
                done |= 1 << color;
                color = 3;
            } else if endpoint != 3 {
                return false;
            }
        } else {
            if endpoint == 3 || done & (1 << endpoint) != 0 { return false; }
            color = endpoint;
            target = board.target[cell as usize] as u16;
        }
        prev = cell as usize;
    }
    color == 3 && done == 7 && seen == u16::MAX
}
// Four independently seeded zones, each with a small timing variation.
// Same seed produces the same schedule for every participant.
fn rhythm_targets(seed: u16) -> [[u16; 2]; 4] {
    let mut state = seed as u32 ^ 0x9e3779b9;
    let mut targets = [[0u16; 2]; 4];
    let mut previous = 12u16;
    for (i, target) in targets.iter_mut().enumerate() {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut zone = ((state >> 16) % 12) as u16;
        if zone == previous { zone = (zone + 1 + (state % 11) as u16) % 12; }
        previous = zone;
        *target = [26 + i as u16 * 26 + ((state >> 24) % 5) as u16, zone];
    }
    targets
}

fn verify(kind: u8, seed: u16, log: &[[u16; 2]], elapsed: u32) -> Option<(u16, u16)> {
    // Invalid sizes formerly failed later. Reject before scanning timestamps.
    let expected = match kind { 0 => 1, 2 => 3, 3 => 16, 4 => 4, _ => return None };
    if log.len() != expected { return None; }
    let last = log.last()?[0];
    if last as u32 > elapsed + 1
        || last > check_limit(kind)
        || (kind >= 3 && log.first()?[0] < 3)
        || last < 3
        || log.windows(2).any(|w| if kind == 3 { w[1][0] < w[0][0] } else { w[1][0] <= w[0][0] })
    {
        return None;
    }
    let quality = match kind {
        0 if log.len() == 1 && log[0][1] == 0 => {
            let pos = (last as i32 * 3 + seed as i32) % 64;
            let diff = (pos - 32).unsigned_abs();
            if diff > 9 {
                return None;
            }
            150 - diff as u16 * 6
        }
        2 if log.len() == 3 => {
            for (i, [t, v]) in log.iter().enumerate() {
                if *v != ((seed / [1, 9, 81][i]) % 9) || *t < MEMORY_INPUT_TICK {
                    return None;
                }
            }
            150 - last.min(90) / 2
        }
        3 if flow_valid(seed, log) => 150 - last.min(180) / 3,
        4 if log.len() == 4 => {
            let mut error = 0u16;
            for (&[t, zone], [due, expected]) in log.iter().zip(rhythm_targets(seed)) {
                let diff = t.abs_diff(due);
                if zone != expected || diff > 5 { return None; }
                error += diff;
            }
            150 - error * 3
        }
        _ => return None,
    };
    Some((last, quality))
}

// Serialize hot messages straight from fixed-size/borrowed data. The JSON
// keys and value types match the existing extension; field order is not a rule.
#[derive(serde::Serialize)]
struct InventoryMessage<'a> {
    #[serde(rename = "type")]
    tag: &'static str,
    quest: FirstFish,
    cash: u64,
    material: u32,
    blank: u8,
    line: u8,
    count: usize,
    fish: Option<&'a (u32,u32)>,
    finish: Option<u32>,
}
#[derive(serde::Serialize)]
struct FightMessage<'a> {
    #[serde(rename = "type")]
    tag: &'static str,
    owner: u32,
    members: &'a [[u32;3]],
    round: u64,
    seed: u16,
    kind: u8,
    phase: u8,
    start: u32,
    end: u32,
    remaining: u32,
    weight: u32,
}
#[derive(serde::Serialize)]
struct BagMessage<'a> {
    #[serde(rename = "type")]
    tag: &'static str,
    page: usize,
    pages: usize,
    items: &'a [(u32,u32)],
}
impl Fishery {
    fn token(&mut self) -> String {
        let mut buf = [0u8; 16];
        self.random.get_or_insert_with(|| std::fs::File::open("/dev/urandom").expect("OS random"))
            .read_exact(&mut buf).expect("OS random");
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut text = Vec::with_capacity(32);
        for b in buf {
            text.push(HEX[(b >> 4) as usize]);
            text.push(HEX[(b & 15) as usize]);
        }
        String::from_utf8(text).expect("hex ASCII")
    }

    fn uninvite(&mut self, invitee: u32, owner: u32) {
        if let Some(owners) = self.invited_by.get_mut(&invitee) {
            owners.remove(&owner);
            if owners.is_empty() { self.invited_by.remove(&invitee); }
        }
    }

    // The cast index survives temporary removal for a join or next round.
    fn remove_indexes(&mut self, f: &Fight) {
        self.casts.remove(f.owner, f.place);
        for &invitee in &f.invites { self.uninvite(invitee, f.owner); }
    }

    pub fn role(&self, id: u32) -> u8 {
        self.roles.get(&id).map_or(0, |m| m.1)
    }
    pub fn deep(&self, id: u32) -> bool {
        self.tokens
            .get(&id)
            .and_then(|t| self.accounts.get(t))
            .is_some_and(|g| g.blank > 0)
    }
    fn notice(&mut self, id: u32, text: &str) {
        self.out.push((id, frame(json!({"type":"notice","text":text}))))
    }
    fn inventory(&mut self, id: u32) {
        let g = &self.accounts[&self.tokens[&id]];
        self.out.push((id, frame(InventoryMessage {
            tag: "inventory", quest: g.first_fish, cash: g.cash,
            material: g.material, blank: g.blank, line: g.line,
            count: g.bag.len(), fish: g.bag.last(), finish: g.craft.map(|v|v.1),
        })));
    }
    fn broadcast(&mut self, f: &Fight) {
        let mut ranks = [[0u32;3];5];
        for (row,m) in ranks.iter_mut().zip(&f.members) {
            *row = [m.id,m.role as u32,m.score];
        }
        let msg = frame(FightMessage {
            tag: "fight", owner: f.owner, members: &ranks[..f.members.len()],
            round: f.round, seed: f.seed, kind: f.kind, phase: f.phase,
            start: f.start, end: f.end, remaining: f.remaining, weight: f.weight,
        });
        if let Some((last,rest)) = f.members.split_last() {
            for m in rest { self.out.push((m.id,msg.clone())); }
            self.out.push((last.id,msg));
        }
    }
    fn round(&mut self, mut f: Fight, tick: u32, rng: &mut SplitMix64) {
        self.next_round += 1;
        f.round = self.next_round;
        let gear = self.accounts.get_mut(&self.tokens[&f.owner]).unwrap();
        f.kind = gear.next_check(rng);
        f.seed = rng.below(match f.kind { 0 => 64, 2 => 729, 3 | 4 => 65536, _ => unreachable!("retired check kind") }) as u16;
        f.start = tick + 8;
        f.end = f.start + check_limit(f.kind) as u32 + 4;
        for m in &mut f.members {
            m.answer = None
        }
        self.deadlines.insert((f.end, f.round), f.owner);
        self.broadcast(&f);
        self.fights.insert(f.owner, f);
    }
    pub fn act(
        &mut self,
        id: u32,
        place: Place,
        target_place: Option<Place>,
        action: Action,
        tick: u32,
        shoal: bool,
        rng: &mut SplitMix64,
    ) {
        if !self.tokens.contains_key(&id) {
            if let Action::Resume { token: Some(key) } = &action {
                if self.online.contains(key) {
                    self.waiting.insert(id);
                    self.out.push((id, frame(json!({"type":"busy"}))));
                    return;
                }
                self.waiting.remove(&id);
            }
            if self.waiting.contains(&id) {
                return;
            }

            let restored = match &action {
                Action::Resume { token: Some(t) }
                    if self.accounts.contains_key(t) && !self.online.contains(t) =>
                {
                    Some(t.clone())
                }
                _ => None,
            };
            let key = restored.unwrap_or_else(|| self.token());
            self.accounts.entry(key.clone()).or_default();
            self.online.insert(key.clone());
            self.tokens.insert(id, key.clone());
            self.out.push((id, frame(json!({"type":"token","token":key}))));
            if !matches!(action, Action::Resume { .. }) {
                self.inventory(id)
            }
        }
        match action {
            Action::Resume { .. } => self.inventory(id),
            Action::FirstFish { turn_in } => {
                if !place.village_head() {
                    return self.notice(id, "Speak to Old Tern on the village green.");
                }
                let g = self.accounts.get_mut(&self.tokens[&id]).unwrap();
                g.first_fish = match (g.first_fish, turn_in) {
                    (FirstFish::Available, false) if g.landed || !g.bag.is_empty() => FirstFish::Ready,
                    (FirstFish::Available, false) => FirstFish::Active,
                    (FirstFish::Ready, true) => {
                        g.material += 1;
                        FirstFish::Complete
                    }
                    (state, _) => state,
                };
                self.inventory(id)
            }
            Action::Bag { page } => {
                let bag = &self.accounts[&self.tokens[&id]].bag;
                let pages = bag.len().div_ceil(8).max(1);
                let page = page.min(pages - 1);
                let mut items = [(0u32,0u32);8];
                let mut len = 0;
                for &item in bag.iter().rev().skip(page * 8).take(8) {
                    items[len] = item;
                    len += 1;
                }
                self.out.push((id, frame(BagMessage {
                    tag: "bag", page, pages, items: &items[..len],
                })));
            }
            Action::Travel => {} // The world handles movement on the simulation thread.
            Action::Cast => {
                if self.roles.contains_key(&id)
                    || !place.still
                    || (!place.dock() && place.layer == 0)
                {
                    return self.notice(id, "Stop at a pier or cast from a boat.");
                }
                if self.casts.occupied(place) {
                    return self.notice(
                        id,
                        "A line is already in the water here. Select the angler to join.",
                    );
                }
                let boss = place.layer == 2;
                let weight = if boss {
                    1_000_000
                } else {
                    10 + rng.below(if shoal { 4000 } else { 400 })
                };
                let f = Fight {
                    owner: id,
                    place,
                    members: vec![Member {
                        id,
                        role: 1,
                        score: 10,
                        answer: None,
                        breaks: 0,
                    }],
                    invites: HashSet::new(),
                    departed: HashSet::new(),
                    weight,
                    value: if boss { 10_000 } else { 10 + weight / 4 },
                    remaining: if boss { 4 } else { 3 },
                    round: 0,
                    seed: 0,
                    kind: 0,
                    start: 0,
                    end: 0,
                    phase: 0,
                };
                self.casts.insert(id, place);
                self.roles.insert(id, (id, 1));
                self.changed.push(id);
                self.round(f, tick, rng);
            }
            Action::Invite { target } => {
                let Some(f) = self.fights.get_mut(&id) else {
                    return;
                };
                if self.roles.contains_key(&target)
                    || f.departed.contains(&target)
                    || !target_place.is_some_and(|p| p.near(place))
                    || f.members.len() + f.invites.len() >= 5
                {
                    return self.notice(id, "No nearby open slot.");
                }
                if f.invites.insert(target) {
                    self.invited_by.entry(target).or_default().insert(id);
                }
                self.out.push((target, frame(json!({"type":"invite","owner":id}))));
                self.notice(id, "A helper slot is reserved.");
            }
            Action::Join { target } => {
                if self.roles.contains_key(&id) || !place.still {
                    return self.notice(id, "Stand still to join a fight.");
                }
                let Some(mut f) = self.fights.remove(&target) else {
                    return self.notice(id, "That line is gone.");
                };
                if !place.near(f.place)
                    || f.departed.contains(&id)
                    || (!f.invites.contains(&id) && f.members.len() + f.invites.len() >= 5)
                {
                    self.fights.insert(target, f);
                    return self.notice(id, "That spot is full or out of reach.");
                }
                let role = if f.invites.remove(&id) {
                    self.uninvite(id, target);
                    2
                } else { 3 };
                f.remaining += 1;
                f.members.push(Member {
                    id,
                    role,
                    score: 0,
                    answer: None,
                    breaks: 0,
                });
                self.roles.insert(id, (target, role));
                self.changed.push(id);
                self.broadcast(&f);
                self.fights.insert(target, f);
            }
            Action::Leave => self.leave(id),
            Action::Check { round, log } => {
                let Some(&(owner, _)) = self.roles.get(&id) else {
                    return;
                };
                let f = self.fights.get_mut(&owner).unwrap();
                if round != f.round || tick < f.start || tick > f.end {
                    return;
                }
                let member = f.members.iter_mut().find(|m| m.id == id).unwrap();
                if member.answer.is_some() {
                    return;
                }
                member.answer =
                    Some(verify(f.kind, f.seed, &log, tick - f.start).unwrap_or((u16::MAX, 0)));
                if f.members.iter().all(|m| m.answer.is_some()) {
                    self.resolve(owner, tick, rng)
                }
            }
            Action::Sell | Action::Harvest | Action::Craft { .. } | Action::Claim => {
                if !place.shop() {
                    return self.notice(id, "Visit the blue-awning shop at the pier.");
                }
                let g = self.accounts.get_mut(&self.tokens[&id]).unwrap();
                match action {
                    Action::Sell | Action::Harvest => {
                        let Some((weight, value)) = g.bag.pop() else {
                            return self.notice(id, "Your creel is empty.");
                        };
                        if matches!(action, Action::Sell) {
                            g.cash += value as u64
                        } else {
                            g.material += 1 + weight / 200
                        }
                    }
                    Action::Craft { part } => {
                        let blank = part == "blank";
                        let level = if blank { g.blank } else { g.line };
                        if (!blank && part != "line")
                            || g.craft.is_some()
                            || level >= 4
                            || g.cash < level as u64 * 10
                            || g.material < 1 + level as u32
                        {
                            return self.notice(
                                id,
                                "Check the workshop price and claim any finished commission.",
                            );
                        }
                        g.material -= 1 + level as u32;
                        g.cash -= level as u64 * 10;
                        g.craft = Some((blank, tick + 100))
                    }
                    Action::Claim => match g.craft {
                        Some((blank, end)) if tick >= end => {
                            if blank {
                                g.blank += 1
                            } else {
                                g.line += 1
                            }
                            g.craft = None
                        }
                        _ => return self.notice(id, "Commission is not ready."),
                    },
                    _ => unreachable!(),
                }
                self.inventory(id)
            }
        }
    }
    fn resolve(&mut self, owner: u32, tick: u32, rng: &mut SplitMix64) {
        let mut f = self.fights.remove(&owner).unwrap();
        self.deadlines.remove(&(f.end, f.round));
        let ranks = rank_members(&f.members);
        for (rank, &i) in ranks[..f.members.len()].iter().enumerate() {
            let m = &mut f.members[i];
            let g = &self.accounts[&self.tokens[&m.id]];
            if let Some((_, q)) = m.answer.filter(|a| a.1 > 0) {
                m.score += [100, 70, 50, 35, 25][rank] * q as u32 / 100;
                f.remaining = f.remaining.saturating_sub(1 + g.blank as u32)
            } else {
                m.breaks += 1;
            }
        }
        if f.remaining == 0 && f.weight == 1_000_000 && f.phase < 2 {
            f.phase += 1;
            f.remaining = 4 + (f.members.len() - 1) as u32;
            self.round(f, tick, rng);
            return;
        }
        if f.remaining == 0 {
            self.remove_indexes(&f);
            let winner = f.members.iter().enumerate()
                .filter(|(_, m)| m.role != 2)
                .max_by_key(|(i, m)| (m.score, m.id == owner, std::cmp::Reverse(*i)))
                .unwrap().1.id;
            let total = f.members.iter().map(|m| m.score as u64).sum::<u64>().max(1);
            for m in &f.members {
                let g = self.accounts.get_mut(&self.tokens[&m.id]).unwrap();
                let cash = if m.id == winner {
                    g.bag.push((f.weight, f.value));
                    g.landed = true;
                    if g.first_fish == FirstFish::Active {
                        g.first_fish = FirstFish::Ready;
                    }
                    0
                } else {
                    let v = if m.score as u64 * 20 >= total {
                        (f.value as u64 * m.score as u64 / (2 * total)).max(1)
                    } else {
                        0
                    };
                    g.cash += v;
                    v
                };
                self.out.push((m.id,frame(json!({"type":"payout","winner":winner,"weight":f.weight,"score":m.score,"cash":cash}))));
                self.inventory(m.id);
                self.roles.remove(&m.id);
                self.changed.push(m.id);
            }
        } else if f.members[0].breaks >= 3 + self.accounts[&self.tokens[&owner]].line {
            self.finish(f, "The owner's line snapped.");
        } else {
            f.members.retain(|m| {
                if m.breaks < 3 + self.accounts[&self.tokens[&m.id]].line {
                    return true;
                }
                f.departed.insert(m.id);
                self.roles.remove(&m.id);
                self.changed.push(m.id);
                self.out
                    .push((m.id, frame(json!({"type":"ended","text":"Your line snapped."}))));
                false
            });
            self.round(f, tick, rng);
        }
    }
    fn finish(&mut self, f: Fight, reason: &str) {
        self.remove_indexes(&f);
        self.deadlines.remove(&(f.end, f.round));
        for m in f.members {
            self.roles.remove(&m.id);
            self.changed.push(m.id);
            self.out.push((m.id, frame(json!({"type":"ended","text":reason}))))
        }
    }
    pub fn leave(&mut self, id: u32) {
        let Some((owner, _)) = self.roles.remove(&id) else {
            return;
        };
        let mut f = self.fights.remove(&owner).unwrap();
        if id == owner {
            self.finish(f, "The owner reeled in.");
            return;
        }
        f.departed.insert(id);
        f.members.retain(|m| m.id != id);
        self.changed.push(id);
        self.out
            .push((id, frame(json!({"type":"ended","text":"You left the fight."}))));
        self.broadcast(&f);
        self.fights.insert(owner, f);
    }
    pub fn disconnect(&mut self, id: u32) {
        self.leave(id);
        self.waiting.remove(&id);
        if let Some(t) = self.tokens.remove(&id) {
            self.online.remove(&t);
        }
        if let Some(owners) = self.invited_by.remove(&id) {
            for owner in owners {
                if let Some(f) = self.fights.get_mut(&owner) { f.invites.remove(&id); }
            }
        }
    }
    pub fn advance(&mut self, tick: u32, rng: &mut SplitMix64) {
        while let Some((&(end, _), &owner)) = self.deadlines.first_key_value() {
            if end > tick {
                break;
            }
            self.resolve(owner, tick, rng)
        }
    }
}

/// The simulation publishes immutable input batches. Only the worker owns
/// accounts and fights. A deadline wakes it even if every angler stays silent.
pub enum Input {
    Act(u32, Place, Option<Place>, Action, bool),
    Leave(u32),
    Disconnect(u32),
}
pub struct Reply {
    pub frames: Vec<(u32, Vec<u8>)>,
    pub players: Vec<(u32, u8, bool)>,
    deadline: Option<u32>,
}
pub struct Worker {
    send: std::sync::mpsc::Sender<(u32, Vec<Input>)>,
    receive: std::sync::mpsc::Receiver<Reply>,
    pub inputs: Vec<Input>,
    deadline: Option<u32>,
}
impl Worker {
    pub fn new(seed: u64) -> Self {
        let (send, commands) = std::sync::mpsc::channel::<(u32, Vec<Input>)>();
        let (results, receive) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("fishery".into())
            .spawn(move || {
                crate::affinity::pin(crate::affinity::Role::Fish,0);
                let mut game = Fishery::default();
                let mut rng = SplitMix64(seed);
                for (tick, inputs) in commands {
                    for input in inputs {
                        match input {
                            Input::Act(id, place, target, action, shoal) => {
                                game.act(id, place, target, action, tick, shoal, &mut rng);
                                game.changed.push(id);
                            }
                            Input::Leave(id) => game.leave(id),
                            Input::Disconnect(id) => game.disconnect(id),
                        }
                    }
                    game.advance(tick, &mut rng);
                    game.changed.sort_unstable();
                    game.changed.dedup();
                    let mut changed = std::mem::take(&mut game.changed);
                    let players = changed.drain(..)
                        .map(|id| (id, game.role(id), game.deep(id)))
                        .collect();
                    game.changed = changed;
                    let frames = std::mem::take(&mut game.out);
                    let deadline = game.deadlines.first_key_value().map(|(&(t, _), _)| t);
                    if results
                        .send(Reply {
                            players,
                            frames,
                            deadline,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .expect("start fishery");
        Self {
            send,
            receive,
            inputs: vec![],
            deadline: None,
        }
    }
    pub fn reply(&mut self) -> Option<Reply> {
        let r = self.receive.try_recv().ok()?;
        self.deadline = r.deadline;
        Some(r)
    }
    pub fn flush(&mut self, tick: u32) {
        if self.inputs.is_empty() && !self.deadline.is_some_and(|t| t <= tick) {
            return;
        }
        self.deadline = None;
        self.send
            .send((tick, std::mem::take(&mut self.inputs)))
            .expect("fishery worker exited")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reference_flow_pairs(seed: u16) -> [[u16; 2]; 3] {
        let n = seed as usize;
        let t = FLOW_TEMPLATES[n % FLOW_TEMPLATES.len()];
        let symmetry = (n / FLOW_TEMPLATES.len()) % 8;
        let transform = |cell: u8| -> u16 {
            let mut x = (cell % 4) as u16;
            let mut y = (cell / 4) as u16;
            if symmetry & 4 != 0 { x = 3 - x; }
            for _ in 0..(symmetry & 3) { (x, y) = (3 - y, x); }
            y * 4 + x
        };
        let a = t[0] as usize;
        let b = t[1] as usize;
        [[transform(t[2]), transform(t[a+1])],
         [transform(t[a+2]), transform(t[b+1])],
         [transform(t[b+2]), transform(t[17])]]
    }

    #[test]
    fn compile_time_flow_tables_match_all_seeds() {
        for seed in 0..=u16::MAX {
            let reference = reference_flow_pairs(seed);
            let board = &FLOW_BOARDS[seed as usize % FLOW_COUNT];
            for cell in 0..16u16 {
                let color = reference.iter().position(|p| p.contains(&cell));
                assert_eq!(board.color[cell as usize],color.map_or(3,|c| c as u8));
                if let Some(c) = color {
                    let other = if reference[c][0] == cell { reference[c][1] } else { reference[c][0] };
                    assert_eq!(board.target[cell as usize] as u16,other);
                }
                for to in 0..16u16 {
                    let near = (cell % 4).abs_diff(to % 4) + (cell / 4).abs_diff(to / 4) == 1;
                    assert_eq!(NEIGHBORS[cell as usize] & (1 << to) != 0,near);
                }
            }
        }
    }

    #[test]
    fn typed_hot_messages_preserve_json_schema_and_ordered_items() {
        fn decode(bytes: &[u8]) -> serde_json::Value {
            assert_eq!(u16::from_le_bytes([bytes[0],bytes[1]]) as usize,bytes.len()-2);
            assert_eq!(bytes[2],0xb1);
            serde_json::from_slice(&bytes[3..]).unwrap()
        }
        let mut g = Fishery::default();
        let mut rng = SplitMix64(81);
        g.act(1,dock(),None,Action::Cast,0,false,&mut rng);
        let f = &g.fights[&1];
        let fight = decode(&g.out.last().unwrap().1);
        assert_eq!(fight,json!({"type":"fight","owner":1,"members":[[1,1,10]],
            "round":f.round,"seed":f.seed,"kind":f.kind,"phase":f.phase,
            "start":f.start,"end":f.end,"remaining":f.remaining,"weight":f.weight}));
        let inventory = g.out.iter().map(|(_,b)|decode(b)).find(|v|v["type"]=="inventory").unwrap();
        assert_eq!(inventory,json!({"type":"inventory","quest":"available","cash":0,
            "material":0,"blank":0,"line":0,"count":0,"fish":null,"finish":null}));
        g.accounts.get_mut(&g.tokens[&1]).unwrap().bag = (0..10).map(|i|(i,i+100)).collect();
        g.act(1,dock(),None,Action::Bag { page: 1 },1,false,&mut rng);
        assert_eq!(decode(&g.out.last().unwrap().1),json!({"type":"bag","page":1,"pages":2,
            "items":[[1,101],[0,100]]}));
    }

    #[test]
    fn cast_index_matches_scan_at_edges_and_after_removals() {
        let mut rng = SplitMix64(84);
        let mut index = CastIndex::default();
        let mut all = Vec::new();
        for id in 0..4096 {
            let p = Place {
                x: rng.below(10001) as f32, y: rng.below(10001) as f32,
                layer: rng.below(3) as u8, still: true,
            };
            index.insert(id, p);
            all.push((id, p));
        }
        for i in 0..12000 {
            let p = if i % 2 == 0 {
                let (_, p) = all[rng.below(all.len() as u32) as usize];
                Place { x: p.x + (rng.below(161) as f32 - 80.), ..p }
            } else {
                Place { x: rng.below(10001) as f32, y: rng.below(10001) as f32,
                    layer: rng.below(3) as u8, still: true }
            };
            assert_eq!(index.occupied(p), all.iter().any(|&(_, q)| p.near(q)));
            if i % 8 == 0 && all.len() > 1 {
                let (id,p) = all.swap_remove(rng.below(all.len() as u32) as usize);
                index.remove(id,p);
            }
        }
        for (id,p) in all { index.remove(id,p); }
        assert!(index.cells.is_empty());
        let p = Place { x: 63.75, y: 64., layer: 1, still: true };
        index.insert(7,p);
        assert!(index.occupied(Place { x: p.x + 40., ..p }));
        assert!(!index.occupied(Place { x: p.x + 40.01, ..p }));
        assert!(!index.occupied(Place { layer: 2, ..p }));
    }

    #[test]
    fn stable_stack_ranks_match_sort_for_all_small_parties() {
        let mut rng = SplitMix64(27);
        for len in 1..=5 {
            for _ in 0..1000 {
                let members: Vec<_> = (0..len).map(|id| Member {
                    id: id as u32, role: 1, score: 0, breaks: 0,
                    answer: match rng.below(5) {
                        4 => None, n => Some((n as u16, 150)),
                    },
                }).collect();
                let mut reference: Vec<_> = (0..len).collect();
                reference.sort_by_key(|&i| members[i].answer.map_or(u16::MAX, |a| a.0));
                assert_eq!(&rank_members(&members)[..len], reference.as_slice());
            }
        }
    }

    #[test]
    fn reverse_invites_and_casts_released_on_terminal_paths() {
        let mut g = Fishery::default();
        let mut rng = SplitMix64(83);
        let a = dock();
        let b = Place { x: a.x + 60., ..a };
        let center = Place { x: a.x + 30., ..a };
        for (id,p) in [(1,a),(2,b)] {
            g.act(id,p,None,Action::Cast,0,false,&mut rng);
            g.act(id,p,Some(center),Action::Invite { target: 9 },1,false,&mut rng);
        }
        assert_eq!(g.invited_by[&9].len(),2);
        g.disconnect(9);
        assert!(g.invited_by.is_empty());
        assert!(g.fights.values().all(|f| f.invites.is_empty()));
        g.act(1,a,Some(center),Action::Invite { target: 9 },2,false,&mut rng);
        g.act(9,center,None,Action::Join { target: 1 },3,false,&mut rng);
        assert!(!g.invited_by.contains_key(&9));
        assert_eq!(g.role(9),2);
        g.leave(1);
        assert!(!g.casts.occupied(a));
        assert!(g.casts.occupied(b));
        g.act(2,b,Some(center),Action::Invite { target: 9 },4,false,&mut rng);
        let f = g.fights.get_mut(&2).unwrap();
        f.remaining = 1;
        f.members[0].answer = Some((10,150));
        g.resolve(2,20,&mut rng);
        assert!(g.casts.cells.is_empty());
        assert!(g.invited_by.is_empty());
        assert!(g.fights.is_empty());
    }

    #[test]
    fn every_account_cycles_all_four_checks_without_repeats_across_catches() {
        let mut rng = SplitMix64(42);
        let mut gear = Gear::default();
        let mut previous = None;
        let mut orders = HashSet::new();
        for _ in 0..100 {
            let mut bag = [0u8; 4];
            for kind in &mut bag {
                *kind = gear.next_check(&mut rng);
                assert_ne!(Some(*kind), previous);
                previous = Some(*kind);
            }
            orders.insert(bag);
            bag.sort();
            assert_eq!(bag, [0, 2, 3, 4]);
        }
        assert!(orders.len() >= 16);
        // Owner state outlives each fight; a short catch cannot reset the bag.
        let mut game = Fishery::default();
        for i in 0..12 {
            game.act(1, dock(), None, Action::Cast, i, false, &mut rng);
            assert!([0, 2, 3, 4].contains(&game.fights[&1].kind));
            let token = game.tokens[&1].clone();
            assert_eq!(game.accounts[&token].check_cursor, ((i + 1) % 4) as usize);
            game.leave(1);
        }
    }

    #[test]
    fn first_fish_credits_the_catch_and_rewards_once_at_the_head() {
        let mut game = Fishery::default();
        let mut rng = SplitMix64(42);
        let head = Place { x: 537.5, y: 687.5, ..dock() };
        let quest = |turn_in| Action::FirstFish { turn_in };
        game.act(1, dock(), None, quest(false), 0, false, &mut rng);
        let token = game.tokens[&1].clone();
        assert!(game.accounts[&token].first_fish == FirstFish::Available);
        game.act(1, head, None, quest(false), 1, false, &mut rng);
        assert!(game.accounts[&token].first_fish == FirstFish::Active);
        game.act(1, dock(), None, Action::Cast, 2, false, &mut rng);
        let f = game.fights.get_mut(&1).unwrap();
        f.remaining = 1;
        f.members[0].answer = Some((10, 150));
        game.resolve(1, 20, &mut rng);
        assert!(game.accounts[&token].first_fish == FirstFish::Ready);
        game.act(1, dock(), None, Action::Sell, 21, false, &mut rng);
        game.act(1, dock(), None, quest(true), 22, false, &mut rng);
        assert_eq!(game.accounts[&token].material, 0);
        for tick in [23, 24] {
            game.act(1, head, None, quest(true), tick, false, &mut rng);
        }
        assert!(game.accounts[&token].first_fish == FirstFish::Complete);
        assert_eq!(game.accounts[&token].material, 1);
    }

    #[test]
    fn retired_trace_never_scores() {
        for seed in 0..729u16 {
            let log = [[26, seed % 9], [27, (seed / 9) % 9], [28, (seed / 81) % 9]];
            assert_eq!(verify(1, seed, &log, 28), None);
        }
    }
    #[test]
    fn check_vectors() {
        let cases: Vec<(u8, u16, Vec<[u16; 2]>, u32, u16)> =
            serde_json::from_str(include_str!("../../../tools/check-vectors.json")).unwrap();
        for (kind, seed, inputs, elapsed, expected) in cases {
            assert_eq!(
                verify(kind, seed, &inputs, elapsed).map_or(0, |v| v.1),
                expected
            )
        }
    }
    fn dock() -> Place {
        Place {
            x: 812.5,
            y: 612.5,
            layer: 0,
            still: true,
        }
    }
    #[test]
    fn extended_pier_is_fishable_but_boarding_slip_is_not() {
        for iy in 0..8 {
            for ix in 0..8 {
                let x = ix as f32 * 1250.;
                let y = iy as f32 * 1250.;
                for (dx, dy, valid) in [(775.,600.,true),(912.5,612.5,true),(924.9,624.9,true),(925.,612.5,false),(912.5,637.5,false),(774.9,612.5,false)] {
                    assert_eq!(Place { x: x + dx, y: y + dy, ..dock() }.dock(), valid);
                }
            }
        }
        let mut g = Fishery::default();
        let mut rng = SplitMix64(42);
        g.act(1, Place { x: 912.5, ..dock() }, None, Action::Cast, 0, false, &mut rng);
        assert!(g.fights.contains_key(&1));
    }
    #[test]
    fn reserved_party_and_departures() {
        let mut g = Fishery::default();
        let mut rng = SplitMix64(0);
        g.act(1, dock(), None, Action::Cast, 0, false, &mut rng);
        for id in 2..=5 {
            g.act(
                1,
                dock(),
                Some(dock()),
                Action::Invite { target: id },
                0,
                false,
                &mut rng,
            )
        }
        g.act(
            6,
            dock(),
            Some(dock()),
            Action::Join { target: 1 },
            1,
            false,
            &mut rng,
        );
        assert_eq!(g.role(6), 0);
        for id in 2..=5 {
            g.act(
                id,
                dock(),
                Some(dock()),
                Action::Join { target: 1 },
                1,
                false,
                &mut rng,
            );
            assert_eq!(g.role(id), 2)
        }
        assert_eq!(g.fights[&1].members.len(), 5);
        g.leave(2);
        g.act(
            2,
            dock(),
            Some(dock()),
            Action::Join { target: 1 },
            2,
            false,
            &mut rng,
        );
        assert_eq!(g.role(2), 0);
        g.act(
            6,
            dock(),
            Some(dock()),
            Action::Join { target: 1 },
            2,
            false,
            &mut rng,
        );
        assert_eq!(g.role(6), 3);
        g.disconnect(1);
        assert!(g.roles.is_empty());
        assert!(g.deadlines.is_empty());
    }
}
