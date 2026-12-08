//! One authoritative world. Transport ownership never partitions visibility.
use crate::{
    fish::{Input, Place, Worker},
    net::{IoHandle, NetEv, NetStats, Peer},
    view::{Grid, View},
};
use rayon::prelude::*;
use std::{
    collections::HashMap,
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tide::{
    core::{core, step_terrain, unit_dir, HotspotPath},
    map::TerrainMap,
    proto::*,
    rng::SplitMix64,
};

pub struct Player {
    pub id: u32,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub layer: u8,
    pub seq: u32,
    role: u8,
    armed: bool,
    dir: (f32, f32),
    shared: Peer,
    use_total: u64,
    last_use: Option<u32>,
    deep: bool,
}
impl Player {
    pub fn flags(&self) -> u8 {
        self.layer | self.role << 2
    }
    fn place(&self) -> Place {
        Place {
            x: self.x,
            y: self.y,
            layer: self.layer,
            still: self.dir == (0., 0.),
        }
    }
}

pub struct World {
    tick: u32,
    rng: SplitMix64,
    map: TerrainMap,
    specialized_movement: bool,
    big: HotspotPath,
    grid: Grid,
    fish: Worker,
    players: Vec<Option<Player>>,
    views: Vec<View>,
    free: Vec<usize>,
    next_id: u32,
    pending: HashMap<u32, (Peer, u32)>,
    conn: HashMap<u32, usize>,
    ids: HashMap<u32, usize>,
    broadcast: Vec<u8>,
}
fn hotspot(out: &mut Vec<u8>, tick: u32, path: &HotspotPath) {
    let i = begin(out, S_HOTSPOT);
    out.u32(tick)
        .f32(path.x as f32)
        .f32(path.y as f32)
        .f32(core().hotspot.radius as f32);
    end(out, i);
}
fn reject(out: &mut Vec<u8>, op: u8, reason: u8) {
    let i = begin(out, S_REJECT);
    out.u8(op).u8(reason);
    end(out, i);
}
impl World {
    pub fn new(seed: u64, map: TerrainMap) -> Self {
        let big = HotspotPath::new(seed, &map);
        let grid = Grid::default();
        let (aoi, sort, lookup, membership) = grid.configuration();
        eprintln!("visibility aoi={aoi} grid_sort={sort} grid_lookup={lookup} membership={membership}");
        let specialized_movement = crate::movement::configured();
        eprintln!("movement={}", if specialized_movement { "specialized" } else { "reference" });
        Self {
            tick: 0,
            rng: SplitMix64(
                seed ^ SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() as u64,
            ),
            map,
            specialized_movement,
            big,
            grid,
            fish: Worker::new(
                seed ^ SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() as u64,
            ),
            players: vec![],
            views: vec![],
            free: vec![],
            next_id: 1,
            pending: HashMap::new(),
            conn: HashMap::new(),
            ids: HashMap::new(),
            broadcast: vec![],
        }
    }
    fn join(&mut self, conn: u32, peer: Peer, raw: String) {
        let id = self.next_id;
        self.next_id += 1;
        let mut name: String = raw
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || " _-.".contains(*c))
            .collect();
        if name.is_empty() || name.len() > 16 {
            name = format!("Angler{id}")
        }
        let x = (self.rng.below(8) * 1250 + 800) as f32 + 12.5;
        let y = (self.rng.below(8) * 1250 + 600) as f32 + 12.5;
        let slot = self.free.pop().unwrap_or_else(|| {
            self.players.push(None);
            self.views.push(View::default());
            self.players.len() - 1
        });
        self.conn.insert(conn, slot);
        self.ids.insert(id, slot);
        let out = &mut self.views[slot].events;
        let i = begin(out, S_WELCOME);
        out.u32(id).u32(self.tick).f32(x).f32(y).str(&name);
        end(out, i);
        hotspot(out, self.tick, &self.big);
        self.players[slot] = Some(Player {
            id,
            name,
            x,
            y,
            layer: 0,
            seq: 0,
            role: 0,
            armed: false,
            dir: (0., 0.),
            shared: peer,
            use_total: 0,
            last_use: None,
            deep: false,
        });
    }
    fn event(&mut self, event: NetEv) {
        match event {
            NetEv::Open { conn, shared } => {
                self.pending.insert(conn, (shared, self.tick));
            }
            NetEv::Close { conn } => {
                self.pending.remove(&conn);
                if let Some(slot) = self.conn.remove(&conn) {
                    let p = self.players[slot].take().unwrap();
                    self.ids.remove(&p.id);
                    self.fish.inputs.push(Input::Disconnect(p.id));
                    self.views[slot] = View::default();
                    self.free.push(slot);
                }
            }
            NetEv::Msg { conn, msg } => {
                if let Some(&slot) = self.conn.get(&conn) {
                    self.handle(slot, msg)
                } else if let Some((peer, _)) = self.pending.remove(&conn) {
                    if let CMsg::Hello { name } = msg {
                        self.join(conn, peer, name)
                    } else {
                        peer.kill()
                    }
                }
            }
        }
    }
    fn handle(&mut self, slot: usize, msg: CMsg) {
        let p = self.players[slot].as_mut().unwrap();
        let out = &mut self.views[slot].events;
        match msg {
            CMsg::Move { seq, dx, dy } => {
                p.dir = unit_dir(dx, dy);
                p.seq = seq;
                if p.armed && p.dir != (0., 0.) {
                    self.fish.inputs.push(Input::Leave(p.id));
                    p.armed = false;
                    p.role = 0
                }
            }
            CMsg::Use { seq } => {
                if p.last_use
                    .is_some_and(|last| self.tick - last < core().use_.cooldown_ticks)
                {
                    return reject(out, C_USE, 15);
                }
                p.last_use = Some(self.tick);
                let idx = core().roll(self.rng.f64());
                p.use_total += core().use_.outcomes[idx].reward;
                let i = begin(out, S_RESULT);
                out.u32(seq).u16(idx as u16).u64(p.use_total);
                end(out, i);
            }
            CMsg::Layer { layer, .. } => {
                if layer >= 4 || !self.map.allowed_at(p.x, p.y, layer) {
                    return reject(out, C_LAYER, 16);
                }
                if !self.map.is_free(layer) && !p.deep {
                    return reject(out, C_LAYER, 17);
                }
                if p.layer != layer {
                    self.fish.inputs.push(Input::Leave(p.id));
                    p.armed = false;
                    p.role = 0;
                    p.layer = layer
                }
            }
            CMsg::Game(bytes) => {
                let id = p.id;
                let place = p.place();
                let Some(action) = crate::fish::command(&bytes) else {
                    return;
                };
                if matches!(action, crate::fish::Action::Travel) {
                    let message = if !place.captain() || !place.still || p.role != 0 {
                        "Meet Captain Orin on foot at the end of the pier."
                    } else if !p.deep {
                        "Commission and claim your first rod blank before the crossing."
                    } else {
                        // The central lake is in the same shared world. Only the
                        // explicit ferry action moves a player between harbors.
                        p.x = 5000.;
                        p.y = 4500.;
                        p.layer = 1;
                        p.armed = false;
                        self.fish.inputs.push(Input::Leave(id));
                        "Welcome to the central lake. Press V to dive."
                    };
                    let i = begin(out, 0xb1);
                    serde_json::to_writer(&mut *out, &serde_json::json!({"type":"notice","text":message})).unwrap();
                    end(out, i);
                    return;
                }
                if matches!(
                    action,
                    crate::fish::Action::Cast | crate::fish::Action::Join { .. }
                ) {
                    p.armed = true
                }
                let target = action
                    .target()
                    .and_then(|id| self.ids.get(&id))
                    .and_then(|&s| self.players[s].as_ref())
                    .map(Player::place);
                let shoal =
                    (place.x - self.big.x as f32).hypot(place.y - self.big.y as f32) <= 200.;
                self.fish
                    .inputs
                    .push(Input::Act(id, place, target, action, shoal));
            }
            CMsg::Hello { .. } => reject(out, C_HELLO, 1),
            CMsg::Ext => {}
        }
    }
    fn simulate(&mut self) {
        if self.tick % 20 == 0 {
            self.pending.retain(|_, (p, t)| {
                if self.tick - *t < 100 {
                    return true;
                }
                p.kill();
                false
            })
        }
        // Select the implementation once per tick, not once per player.
        if self.specialized_movement {
            for p in self.players.iter_mut().flatten() {
                if p.dir != (0., 0.) {
                    (p.x, p.y) = crate::movement::step(&self.map, p.x, p.y, p.dir.0, p.dir.1, p.layer)
                }
            }
        } else {
            for p in self.players.iter_mut().flatten() {
                if p.dir != (0., 0.) {
                    (p.x, p.y) = step_terrain(&self.map, p.x, p.y, p.dir.0, p.dir.1, p.layer)
                }
            }
        }
        if self.tick > 0 && self.tick % 1200 == 0 {
            self.big.seek((self.tick / 1200) as u64, &self.map);
            hotspot(&mut self.broadcast, self.tick, &self.big)
        }
        while let Some(reply) = self.fish.reply() {
            for (id, frame) in reply.frames {
                if let Some(&slot) = self.ids.get(&id) {
                    self.views[slot].events.extend_from_slice(&frame)
                }
            }
            for (id, role, deep) in reply.players {
                if let Some(&slot) = self.ids.get(&id) {
                    let p = self.players[slot].as_mut().unwrap();
                    p.role = role;
                    p.deep = deep
                }
            }
        }
        self.fish.flush(self.tick);
    }
    fn fanout(&mut self, stats: &NetStats) -> (u64, usize) {
        let chunks = crate::udp::chunk_broadcast(&self.broadcast);
        let broadcast = &self.broadcast;
        let players = &self.players;
        let grid = &self.grid;
        let tick = self.tick;
        let totals = self
            .views
            .par_iter_mut()
            .enumerate()
            .filter_map(|(i, v)| {
                let p = players[i].as_ref()?;
                let candidates = v.build(p, players, grid, tick);
                let bytes = match &p.shared {
                    Peer::Udp(s) => crate::udp::send_tick(
                        s,
                        &v.events,
                        &chunks,
                        &[],
                        &v.tail,
                        &grid.wire,
                        &v.runs,
                        tick,
                        stats,
                    ),
                    Peer::Tcp(s) => {
                        let mut o = s.out.lock().unwrap();
                        let mut buf = o.take_spare();
                        buf.extend_from_slice(&v.events);
                        buf.extend_from_slice(broadcast);
                        for run in &v.runs {
                            for block in grid.wire[run.clone()].chunks(100) {
                                let i = begin(&mut buf, S_STATE);
                                buf.u32(tick).u16(block.len() as u16);
                                buf.extend_from_slice(block.as_flattened());
                                end(&mut buf, i);
                            }
                        }
                        buf.extend_from_slice(&v.tail);
                        let n = buf.len();
                        if o.bytes > crate::net::MAX_BACKLOG {
                            p.shared.kill()
                        } else {
                            o.push_own(buf)
                        }
                        n as u64
                    }
                };
                v.events.clear();
                Some((bytes, candidates))
            })
            .reduce(|| (0, 0), |(a, b), (c, d)| (a + c, b + d));
        crate::udp::flush_workers(stats);
        self.broadcast.clear();
        totals
    }
}
// Stage timing measures actual server work (not client-side tick jitter).
// Fixed 100-tick windows, with nearest-rank p95 and p99.
fn micros(d: Duration) -> u64 { d.as_micros() as u64 }

pub fn run(mut w: World, ios: Vec<Arc<IoHandle>>, stats: Arc<NetStats>) {
    let mut deadline = Instant::now();
    let mut scratch = Vec::new();
    let mut samples = Vec::<[u64; 7]>::with_capacity(100);
    let (mut candidates, mut bytes) = (0, 0);
    while !crate::training::requested() {
        let start = Instant::now();
        for io in &ios {
            std::mem::swap(&mut *io.inbox.lock().unwrap(), &mut scratch);
            for ev in scratch.drain(..) { w.event(ev) }
        }
        let input_done = Instant::now();
        w.simulate();
        let sim_done = Instant::now();
        w.grid.rebuild(&w.players);
        let grid_done = Instant::now();
        let (b, c) = w.fanout(&stats);
        let fan_done = Instant::now();
        bytes += b;
        candidates += c;
        for io in &ios { io.tick_flush() }
        w.tick += 1;
        let done = Instant::now();
        samples.push([
            micros(input_done - start),
            micros(sim_done - input_done),
            micros(grid_done - sim_done),
            micros(fan_done - grid_done),
            micros(done - fan_done),
            micros(done - start),
            micros(start.saturating_duration_since(deadline)),
        ]);
        if samples.len() == 100 {
            let mut p95 = [0; 7];
            let mut p99 = [0; 7];
            let mut values = [0; 100];
            for stage in 0..7 {
                for (i, s) in samples.iter().enumerate() { values[i] = s[stage]; }
                values.sort_unstable();
                p95[stage] = values[94];
                p99[stage] = values[98];
            }
            let overruns = samples.iter().filter(|s| s[5] > 50_000).count();
            eprintln!(
                "tick {} online {} fanout p99 {}us candidates/tick {} bytes/player/s {} tx drops {} work p95/p99 {}/{}us input/sim/grid/wake p99 {}/{}/{}/{}us schedule_late p99 {}us work_overruns {}/100",
                w.tick, w.ids.len(), p99[3], candidates / 100,
                bytes / 5 / w.ids.len().max(1) as u64, stats.tx_drops.load(Ordering::Relaxed),
                p95[5], p99[5], p99[0], p99[1], p99[2], p99[4], p99[6], overruns
            );
            samples.clear();
            bytes = 0;
            candidates = 0;
        }
        deadline += Duration::from_millis(50);
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::ConnShared;
    #[test]
    fn visibility_matches_naive_reference_over_movement_and_identity_churn() {
        for mode in ["lanes","mask","word"] { visibility_reference(mode); }
    }

    fn visibility_reference(mode: &str) {
        use std::collections::HashSet;
        let mut w = World::new(42, TerrainMap::open());
        if !w.grid.force_membership(mode) { return; }
        let peer = Peer::Tcp(Arc::new(ConnShared {
            out: Default::default(), kill: Default::default(),
        }));
        for id in 0..260 {
            w.join(id, peer.clone(), format!("Test{id}"));
        }
        let viewer = w.players[0].as_mut().unwrap();
        viewer.x = 5000.;
        viewer.y = 5000.;
        let mut rng = SplitMix64(1234);
        let mut known = HashSet::<u32>::new();
        for tick in 0..160u32 {
            for (i, p) in w.players.iter_mut().enumerate().skip(1) {
                let p = p.as_mut().unwrap();
                if tick < 4 {
                    p.x = 5000.;
                    p.y = 5000.;
                } else if tick == 4 || rng.below(3) == 0 {
                    p.x = 5000. + rng.below(351) as f32 - 175.;
                    p.y = 5000. + rng.below(351) as f32 - 175.;
                    p.layer = rng.below(4) as u8;
                }
                if tick % 7 == 0 && i == 1 + (tick as usize / 7) % 259 {
                    p.id = 70_000 + tick; // fresh ID, reused slot, sparse path
                    p.x = 5010.;
                    p.y = 5000.;
                }
            }
            let due = tick % 4;
            let mut want_state = HashSet::new();
            let mut want_info = HashSet::new();
            let mut want_left = HashSet::new();
            for p in w.players.iter().skip(1).flatten() {
                let d = (p.x - 5000.).powi(2) + (p.y - 5000.).powi(2);
                let was_known = known.contains(&p.id);
                let radius: f32 = if p.id % 4 == due { 155. } else { 50. };
                if d <= radius * radius && (was_known || d <= 150. * 150.) {
                    want_state.insert(p.id);
                    if known.insert(p.id) { want_info.insert(p.id); }
                }
            }
            known.retain(|id| {
                if *id % 4 == due && !want_state.contains(id) {
                    want_left.insert(*id);
                    false
                } else { true }
            });
            w.grid.rebuild(&w.players);
            let v = &mut w.views[0];
            v.events.clear();
            v.build(w.players[0].as_ref().unwrap(), &w.players, &w.grid, tick);
            let mut actual_state = HashSet::new();
            for r in &v.runs {
                for rec in &w.grid.wire[r.clone()] {
                    assert!(actual_state.insert(u32::from_le_bytes(rec[..4].try_into().unwrap())));
                }
            }
            let (mut actual_info, mut actual_left) = (HashSet::new(), HashSet::new());
            for_each_frame(&v.events, |op, body| {
                let mut rd = Rd::new(body);
                match op {
                    S_INFO => { assert!(actual_info.insert(rd.u32().unwrap())); }
                    S_LEAVE => {
                        assert_eq!(rd.u32().unwrap(), tick);
                        for _ in 0..rd.u16().unwrap() {
                            assert!(actual_left.insert(rd.u32().unwrap()));
                        }
                    }
                    _ => panic!("unexpected opcode {op}"),
                }
                true
            }).unwrap();
            assert_eq!(actual_state, want_state, "STATE tick {tick}");
            assert_eq!(actual_info, want_info, "INFO tick {tick}");
            assert_eq!(actual_left, want_left, "LEAVE tick {tick}");
        }
    }

    #[test]
    fn cross_layer_visibility_and_churn() {
        let mut w = World::new(42, TerrainMap::open());
        for id in 1..=2 {
            w.join(
                id,
                Peer::Tcp(Arc::new(ConnShared {
                    out: Default::default(),
                    kill: Default::default(),
                })),
                format!("Test{id}"),
            );
        }
        let origin = (
            w.players[0].as_ref().unwrap().x,
            w.players[0].as_ref().unwrap().y,
        );
        let mut observe = |tick: u32, distance: f32, reuse: bool| {
            let p = w.players[1].as_mut().unwrap();
            p.layer = 1;
            p.x = origin.0 + distance;
            p.y = origin.1;
            if reuse {
                p.id = 6;
            }
            w.grid.rebuild(&w.players);
            let v = &mut w.views[0];
            v.events.clear();
            v.build(w.players[0].as_ref().unwrap(), &w.players, &w.grid, tick);
            let mut ops = vec![];
            for_each_frame(&v.events, |op, _| {
                ops.push(op);
                true
            })
            .unwrap();
            (v.runs.iter().map(|r| r.len()).sum::<usize>(), ops)
        };
        assert_eq!(observe(0, 50., false), (1, vec![S_INFO]));
        assert_eq!(observe(1, 90., false).0, 0);
        assert_eq!(observe(2, 150., false).0, 1);
        assert_eq!(observe(6, 155., false).0, 1);
        assert_eq!(observe(10, 155.25, false), (0, vec![S_LEAVE]));
        assert_eq!(observe(11, 49., false), (1, vec![S_INFO]));
        assert_eq!(observe(14, 49., true), (1, vec![S_INFO, S_LEAVE]));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod packing_benchmark {
    use super::*;
    use crate::net::ConnShared;
    use std::{net::UdpSocket, os::fd::AsRawFd};

    /// Isolates the copy-versus-iovec choice from the GSO and batching gains.
    /// Both paths send identical datagrams for the same dense snapshot.
    #[test]
    #[ignore = "loopback packing microbenchmark"]
    fn crowded_snapshot() {
        let mut world = World::new(42, TerrainMap::open());
        let peer = Peer::Tcp(Arc::new(ConnShared {
            out: Default::default(),
            kill: Default::default(),
        }));
        let mut rng = SplitMix64(42);
        for n in 0..4096 {
            world.join(n, peer.clone(), n.to_string());
            let p = world.players[n as usize].as_mut().unwrap();
            p.x = 5000. + (rng.f64() as f32 - 0.5) * 400.;
            p.y = 5000. + (rng.f64() as f32 - 0.5) * 400.;
        }
        let viewer = world.players[0].as_mut().unwrap();
        viewer.x = 5000.;
        viewer.y = 5000.;
        world.grid.rebuild(&world.players);
        let view = &mut world.views[0];
        let checks = view.build(
            world.players[0].as_ref().unwrap(),
            &world.players,
            &world.grid,
            0,
        );
        let expected = world
            .players
            .iter()
            .flatten()
            .skip(1)
            .filter(|p| {
                let d = (p.x - 5000.).hypot(p.y - 5000.);
                d <= 50. || (p.id % 4 == 0 && d <= 150.)
            })
            .count();
        assert_eq!(expected, view.runs.iter().map(|r| r.len()).sum::<usize>());
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        tx.connect(rx.local_addr().unwrap()).unwrap();
        let mut chunks: Vec<Vec<&[u8]>> = vec![vec![]];
        let mut room = 105;
        for range in &view.runs {
            let mut run = range.clone();
            while run.start < run.end {
                if room == 0 {
                    chunks.push(vec![]);
                    room = 105
                }
                let n = room.min(run.len());
                chunks
                    .last_mut()
                    .unwrap()
                    .push(world.grid.wire[run.start..run.start + n].as_flattened());
                room -= n;
                run.start += n;
            }
        }
        let mut buf = Vec::with_capacity(1400);
        let mut iov = Vec::with_capacity(105);
        let mut read = [0; 1400];
        for scatter in [true, false, false, true] {
            let start = Instant::now();
            for _ in 0..2000 {
                for parts in &chunks {
                    let sent = if scatter {
                        iov.clear();
                        iov.extend(parts.iter().map(|p| libc::iovec {
                            iov_base: p.as_ptr() as *mut _,
                            iov_len: p.len(),
                        }));
                        // All slices live in the immutable grid until writev returns.
                        let n =
                            unsafe { libc::writev(tx.as_raw_fd(), iov.as_ptr(), iov.len() as i32) };
                        assert!(n > 0);
                        n as usize
                    } else {
                        buf.clear();
                        for part in parts {
                            buf.extend_from_slice(part)
                        }
                        tx.send(&buf).unwrap()
                    };
                    assert_eq!(rx.recv(&mut read).unwrap(), sent);
                }
            }
            eprintln!(
                "scatter={scatter} candidates={checks} records={expected} spans={} elapsed={:?}",
                view.runs.len(),
                start.elapsed()
            );
        }
    }
}
