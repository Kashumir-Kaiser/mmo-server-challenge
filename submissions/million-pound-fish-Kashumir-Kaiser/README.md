# Million-Pound Fish

**A fishing MMORPG about starting with a simple rod and eventually challenging a million-pound leviathan.**

Explore a shared tropical archipelago, study legendary fishing techniques, cultivate your character, craft equipment and catch increasingly powerful fish. Inspired by the over-the-top fishing fantasy of *Câu Cá Vạn Cân*, with an original world, characters and progression systems.

Built for the [MMO Server Challenge](https://github.com/arjaythedev/mmo-server-challenge): a complete playable browser game backed by a Rust server designed for sustained high concurrency on a single machine.

[Gameplay](#gameplay) · [Controls](#controls) · [Build and run](#build-and-run) · [Server architecture](#server-architecture) · [Optimization choices](#optimization-choices) · [Validation](#validation)

## Gameplay

### From a village angler to an ocean sovereign

Start in Ternhaven and meet Old Tern. Complete your first catch to unlock a skiff, then sail to the four regional fishing schools: Dragonhook, Yin-Yang, Jade Current and Stormfang. Each teaches a different approach to fishing combat.

| System | What players can do |
| --- | --- |
| Exploration | Travel between islands, visit villages and workshops, dive into the trench, discover hidden fishing grounds. |
| Fishing combat | Complete strike, memory, knotwork and rhythm challenges, and use equipped techniques during the fight. |
| Cultivation | Improve rank, school mastery and technique proficiency; unlock advanced skills and legendary teachings. |
| Equipment | Sell or harvest catches, upgrade rods and lines, forge fittings, refine tackle, craft bait and improve skiffs. |
| World ecology | Find rare and mutated fish, tides, regional shoals, migrations and roaming giants. |
| Multiplayer | Fish alone, cooperate with invited helpers or compete for a catch; form parties and guilds, chat, trade and enter tournaments. |
| Endgame | Earn regional boss permits, complete legendary contracts and challenge the Million-Pound Leviathan and ascended guardians. |

Progression and catch rewards are authoritative on the server. The MMO supports ordinary human players through its browser client and uses the same gameplay implementation for all connections.

## Controls

| Control | Action |
| --- | --- |
| WASD / arrow keys | Walk or steer the skiff |
| E | Interact with NPCs, shops and nearby boarding points |
| Space / click water | Cast; follow the active fishing challenge |
| 1–9 | Answer a memory challenge |
| Q / R / F / T | Prepare equipped techniques during an encounter |
| B / V | Board a skiff / dive when unlocked |
| I | Inventory and quests |
| K | Skill tree and technique loadout |
| M | World chart |
| P | Nearby crew |
| Enter | Chat |
| Esc | Leave the fishing encounter |

**First objective:** speak with Old Tern, accept the first-fish quest, catch a fish from the pier and report it. Your skiff license opens the wider archipelago.

## Build and run

### Requirements

| Component | Specification |
| --- | --- |
| Scoring machine | AWS c6in.2xlarge, 8 vCPUs, 16 GB RAM, 12.5 Gbps sustained NIC |
| OS | Ubuntu 24.04 |
| Server | Rust, pinned toolchain (1.100.1 on clean installation), Cargo.lock |
| Browser | HTML, CSS, JavaScript and Canvas; standard challenge WebSocket bridge |
| Network | Ordinary Linux UDP sockets, 16 consecutive ports |
| Game world | One authoritative 10,000 × 10,000 world; 20 ticks per second |

### Start the server

From this submission directory, install dependencies as root on a clean machine, then build and run as a normal user:

```sh
sudo bash install.sh
bash build.sh
HOTSPOT_SEED=42 PORT=7000 bash run.sh
```

The sample seed and port are for local use. Official runs supply their own values. The launcher runs the production executable in the foreground, opens UDP ports PORT through PORT+15 and loads the committed terrain map. Build and runtime dependencies are contained in this submission; no prebuilt binaries, benchmark scripts or local result files are required.

### Play in your browser

With the server running, use the competition's standard bridge. From the challenge repository root:

```sh
cargo build --release -p tide-bridge
TIDE_SERVER=127.0.0.1:7000 ./target/release/tide-bridge \
  --listen 127.0.0.1:8090 \
  --web submissions/million-pound-fish-Kashumir-Kaiser/web \
  --data submissions/million-pound-fish-Kashumir-Kaiser/data
```

Open **http://127.0.0.1:8090**. The browser connects to the bridge over the same-origin /ws endpoint. The bridge is the organizer's client gateway, not an extra machine used by the scored server.

## Server architecture

```text
 Browser / ordinary UDP clients
                 |
        16 UDP listening ports
                 |
        2 grouped RX event loops
                 |
        Authoritative tick inbox
                 |
     20 Hz simulation (movement, USE,
       layers, accounts and hotspot)
          |                  |
    Spatial snapshot    Fishing worker
          |             (commands/events,
          |              round deadlines)
     4 fan-out workers       |
          |<--- gameplay replies
          |
     Per-client reliable events + STATE + TICK_END
          |
     Bounded producer/sender queues
          |
        2 async UDP senders
          |
     sendmmsg / UDP GSO -> clients
```

The simulation and fishing worker are separate from the network workers. All roles share the eight-vCPU machine under Linux scheduling; the diagram shows logical workers, not reserved or exclusive CPU cores. The fan-out stage constructs per-viewer output from a shared immutable spatial snapshot. Reliable INFO, LEAVE and gameplay events retain their sequencing and retransmission behavior. STATE and TICK_END retain their normal unreliable transport semantics.

### Why the server is designed for the hold

**Sustained capacity matters more than the highest population reached in a short ramp.** A server that briefly handles a larger crowd but suffers recurring tick spikes during the five-minute confirmation loses that higher score. This submission treats tail latency, especially p95 and p99 tick-arrival jitter, as a primary optimization constraint.

| Official criterion | Pass requirement |
| --- | --- |
| Tick-arrival jitter | p95 < 50 ms; p99 < 100 ms |
| Input-to-response latency | p95 < 100 ms; p99 < 150 ms |
| Missed ticks + dropped connections | < 0.5% combined |
| Visibility | At least 99.9% of checks pass, subject to the referee's out-of-range limit |
| Confirmation | Pass the official 300-second hold, including hotspot crowd checks |
| Tie-breakers | Lower hold tick-jitter p99, then fewer bytes per player |

See the organizer's [frozen core rules](../../docs/CORE.md#scoring) and [pass marks](../../docs/CORE.md#what-the-bots-do) for the full requirements, including exact movement, USE odds, terrain, coverage and wire validation.

The engineering priorities are therefore:

- Reduce the worst-case work per tick, not only average throughput.
- Balance crowded and sparse viewers across workers so a single slow fan-out task does not dominate the tick.
- Reduce scheduler wakeups, shared atomic contention, buffer allocation and per-packet syscalls.
- Bound cached memory and queued work; preserve synchronization instead of allowing an unchecked backlog to accumulate.
- Preserve all authoritative game and wire semantics even in crowded hotspot transitions.

## Optimization choices

The submission uses a fixed production profile selected for the official eight-vCPU Linux host. [build.sh](build.sh) controls compilation and [run.sh](run.sh) defines the runtime settings. The following inventory describes **every explicit runtime selection and enabled build feature**, as well as the important always-on server and browser improvements. Expected benefits are engineering rationales, not measured speedup claims for the current combination.

### 1. Always-on foundations

| Area | Implementation |
| --- | --- |
| Shared world | One global spatial grid across layers and ports. No shards, instances or hidden bot-only zones. |
| Visibility | Exact 150-unit entry and 155-unit retention radii; immediate near visibility within 50 units; four stable subject phases for far updates. Permanent identity membership and exact ordered departures. |
| Data layout | Separate hot movement/spatial data from colder player metadata; contiguous coordinate arrays for SIMD and reusable spatial scratch storage. |
| Snapshot encoding | Encode each 13-byte position record once in grid order. Reuse contiguous visible ranges across viewers rather than serializing individual records again for every recipient. |
| Transport | Ordinary kernel UDP, batched sends using sendmmsg and UDP GSO; reuse packet buffers, avoid copying large packed snapshots when splitting them into owned shared ranges. |
| Parsing | Borrow incoming reliable data and validate length, sequence and contents without constructing unnecessary intermediate objects. |
| Gameplay | Separate event/deadline-driven fishing worker, dense stable account slots, indexed encounters, precompiled knotwork boards and typed JSON frame serialization. |
| Resource lifetime | Reuse scratch allocations and encode common gameplay replies once where recipients genuinely share the same data. |
| Timing diagnostics | Record simulation, grid, fan-out, I/O and overall tick work to identify latency spikes; actual packet counters remain distinct from referee-observed timing. |

### 2. Compiler and build-time optimization

Rust is compiled from source on the execution host using the locked dependency graph.

| Build choice | Selected configuration |
| --- | --- |
| Optimization level | `opt-level = 3` |
| Link-time optimization | Fat LTO |
| Code generation units | 1 |
| CPU target | `-C target-cpu=native` |
| Debug information | `debug = 1` for diagnostics |
| Development mode | Disabled; production executable only |

The CPU target is detected on the build machine. No approximate floating-point flags or unsupported instruction-set assumptions are required. Visibility and movement still use supported-instruction checks and exact scalar fallback.

| Cargo feature | Purpose |
| --- | --- |
| `compact-accounts` | Move optional account books behind lazy allocations; reduce the always-resident account row. |
| `udp-mailbox-isolated` | Separate RX- and TX-written mailbox fields on cache-line boundaries; reduce false sharing. |
| `udp-queue-soa` | Store reliable sequence/tick metadata separately from payload owners; scan the compact metadata first. |
| `udp-lazy-reorder` | Allocate the reorder container only after the first out-of-order message. |
| `udp-native-address` | Encode the immutable native socket address once per session; avoid repeated address conversion for sends. |
| `udp-class-bitmap` | Track occupied allocation-size classes with a bitmap; skip empty bins while retaining exact capacity checks. |
| `udp-compact-out` | Use checked u16 socket indices and u8 segment counts in internal send descriptors; widen on use and preserve all wire fields. |

### 3. Runtime optimization profile

Thread counts: **2 UDP receive loops, 4 fan-out workers, 2 asynchronous senders**. The simulation and event-driven gameplay worker share CPU time with these threads. No fixed CPU-number assumptions or hard affinity masks are used.

#### Spatial indexing, visibility and movement

| Runtime setting | Selected value | Purpose |
| --- | --- | --- |
| `TIDE_UDP_IO` | `2` | Group all 16 UDP sockets into two event loops instead of one thread per port; reduce scheduler pressure. |
| `TIDE_AOI` | `auto` | Select AVX2 when supported; fall back to the exact scalar kernel. |
| `TIDE_AOI_BATCH` | `64` | Process up to 64 contiguous position candidates per wide mask operation; amortize dispatch and coordinate broadcasts. |
| `TIDE_CELL_BOUNDS` | `subcell` | Use conservative 5-unit subcell bounds to reject distant ranges or accept guaranteed-near geometry without changing exact radii. |
| `TIDE_MEMBERSHIP` | `mask` | Use bit masks and stable player identities for visibility; retain the specialized dense mask path. |
| `TIDE_MEM_STORAGE` | `dense` | Keep dense membership words for direct indexed access, with the existing sparse fallback for high IDs. |
| `TIDE_MEM_DEPARTURES` | `direct` | Compare old/new word sets directly by storage layout; preserve LEAVE order and avoid repeated lookups. |
| `TIDE_STATE_COUNT` | `mask` | Accumulate exact visible counts from accepted masks while building runs; avoid a separate count traversal. |
| `TIDE_GRID_RECORD` | `packed` | Sort compact 64-bit key/ID/slot records and recover authoritative positions; use the lossless wider fallback when a value cannot fit. |
| `TIDE_GRID_SORT` | `radix-fused` | Fuse the two 10-bit radix histograms and skip constant digits; avoid comparison sorting on the ordinary packed path. |
| `TIDE_GRID_LOOKUP` | `direct` | Use direct row/column range offsets to find contiguous spatial candidates. |
| `TIDE_GRID_PARALLEL` | `4096` | Parallelize eligible spatial snapshot publication above the configured population threshold using the existing worker pool. |
| `TIDE_GRID_LIVE` | `on` | Cache sorted live-slot indices and rebuild only on occupancy changes; avoid loading vacant player rows. |
| `TIDE_WORLD_INDEX` | `paged` | Use lazy, tagged pages for connection and player-ID lookup, with full-key overflow handling. |
| `TIDE_SIM_ITER` | `simd-parallel` | Process movement in parallel SIMD tiles when supported, retaining scalar fallback and exact terrain checks. |
| `TIDE_MOVEMENT` | `specialized` | Specialize frozen movement constants, reuse cell calculations and preserve the original collision-slide priority. |
| `TIDE_FANOUT` | `weighted` | Split viewer work using previous-tick candidate and byte counts; improve load balance during crowded snapshots. |

#### UDP receive and input delivery

| Runtime setting | Selected value | Purpose |
| --- | --- | --- |
| `TIDE_RX_BATCH` | `1` | Use Linux recvmmsg to receive multiple datagrams per syscall; preserve individual packet boundaries. |
| `TIDE_RX_WIDTH` | `32` | Allow up to 32 datagrams per receive batch. |
| `TIDE_RX_ADAPTIVE` | `on` | Adjust requested receive width to observed batch occupancy; avoid excessive setup during sparse traffic. |
| `TIDE_RX_DESC_REUSE` | `on` | Rearm reusable receive descriptors instead of rebuilding the full descriptor bank every call. |
| `TIDE_RX_READY_ONLY` | `on` | Visit ready or budget-exhausted sockets first, retaining periodic recovery probes. |
| `TIDE_RX_INDEX` | `direct` | Use a direct candidate cache and dense receive-local rows; validate full address and cookie, with authoritative lookup on misses. |
| `TIDE_RX_LAZY_LIMITS` | `on` | Reset rate counters lazily by flush epoch rather than walking every connection. |
| `TIDE_RX_IDLE_INDEX` | `on` | Schedule exact idle deadlines and identity-checked close notices; avoid periodic full session scans. |
| `TIDE_RX_FAST_FRAME` | `on` | Specialize validated single-frame MOVE, USE and LAYER decoding; retain the general decoder for other streams. |
| `TIDE_RX_FAST_DATA` | `on` | Validate and decode a one-message DATA reliable header once; preserve the reference parser for other layouts. |
| `TIDE_RX_INBOX_SWAP` | `on` | Transfer an event vector allocation when the target tick inbox is empty; otherwise append in order. |
| `TIDE_RX_REORDER_HINT` | `on` | Cache the minimum pending reliable sequence to skip impossible reorder lookups. |
| `TIDE_TX_RING` | `32` | Use a bounded 32-batch SPSC ring per producer/sender lane; retain completion synchronization and backpressure. |

#### UDP transmission, scheduling and allocation

| Runtime setting | Selected value | Purpose |
| --- | --- | --- |
| `TIDE_TX_RING_CACHE` | `on` | Cache endpoint-local cursors; refresh shared cursors at capacity boundaries. |
| `TIDE_TX_RING_WAKE_GATE` | `on` | Arm and recheck before sleeping; avoid unnecessary wake notifications. |
| `TIDE_TX_RING_SPARSE` | `on` | Use a ready-lane bitmap to avoid visiting inactive queues. |
| `TIDE_TX_RING_COALESCE` | `on` | Notify on a new nonempty ready epoch rather than every publication; retain wake checks. |
| `TIDE_TX_RING_COMPLETION_BURST` | `on` | Publish completion after bounded groups of processed batches; reduce shared atomic stores. |
| `TIDE_TX_RING_DRAIN_ONCE` | `on` | Capture fixed published targets after fan-out joins; avoid repeatedly reading unchanged cursors. |
| `TIDE_TX_DIRTY_FLUSH` | `on` | Flush exactly the dirty socket queues rather than walking every empty socket batch. |
| `TIDE_TX_SHARDED_POOL` | `on` | Shard asynchronous packet/batch recycling by sender; reduce contention on returned allocations. |
| `TIDE_TX_SIZE_CLASSES` | `on` | Reuse capacity-classified packet buffers to reduce allocation and growth. |
| `TIDE_TX_SHARED_CLASSES` | `on` | Classify shared recycled buffers by their actual allocation capacity; preserve byte and count budgets. |
| `TIDE_TX_BATCH_CACHE` | `8` | Refill up to eight reusable empty batch vectors at a time to amortize pool locking. |
| `TIDE_TX_LAZY_QUEUE` | `on` | Allocate an async queue replacement only on its next actual push. |
| `TIDE_TX_DESC` | `template` | Reuse a per-sender descriptor bank and constant GSO control templates; rearm fields for each syscall. |
| `TIDE_TX_SHARED_GSO` | `on` | Share immutable UDP_SEGMENT control bytes within a sendmmsg batch. |
| `TIDE_TX_CONTIG_SEND` | `on` | Use the specialized contiguous-buffer sender when eligible; preserve the general fallback. |
| `TIDE_TX_PLANNED_PACK` | `on` | Precompute eligible multi-segment snapshot sizes and headers; reserve once and avoid final header patching. |
| `TIDE_TX_SINGLE_PACK` | `on` | Use the exact single-datagram packing path when the snapshot and TICK_END fit. |
| `TIDE_TX_EARLY_UNLOCK` | `on` | Release the session mutex after reliable data and header state are captured, before packing immutable STATE data. |
| `TIDE_NET_STATS_BATCH` | `on` | Accumulate actual diagnostic byte/drop counters per owner and publish in batches; the referee's metrics remain independent. |
| `TIDE_UDP_SPLIT_RELIABLE` | `on` | Separate receive-owned sequencing from send-owned reliable output; reduce shared session-lock contention. |

#### Reliable messages and gameplay state

| Runtime setting | Selected value | Purpose |
| --- | --- | --- |
| `TIDE_REL_ACK_FAST` | `on` | Skip duplicate/older ACK work and redundant frontier publication; clamp advancing ACKs as before. |
| `TIDE_REL_ACK_CLEAR` | `on` | Clear fully acknowledged eligible contiguous queues in one operation; preserve partial-ACK handling. |
| `TIDE_REL_SCAN` | `auto` | Use AVX2 reliable metadata scanning where supported by the selected layout; fall back to scalar. |
| `TIDE_REL_BODY` | `inline` | Keep short reliable payloads inline rather than allocating a separate vector. |
| `TIDE_REL_EVENT_MOVE` | `shared` | Transfer eligible encoded event ownership and share complete chunks without changing frame boundaries. |
| `TIDE_RX_FLAT_REORDER` | `on` | Use the bounded flat reliable reorder container instead of the tree alternative. |
| `TIDE_TX_RESEND_HINT` | `on` | Skip known quiet prefixes until their next eligible resend; preserve timing and sequence order. |
| `TIDE_FISH_SESSIONS` | `paged` | Use a paged session directory to route gameplay requests to stable account slots. |
| `TIDE_ACCOUNT_KEYS` | `raw` | Decode canonical account tokens into exact raw 128-bit keys; preserve token identity and fallback handling. |
| `TIDE_PROGRESS_ROWS` | `sparse` | Allocate sparse progression/atlas rows on demand and promote to dense storage when appropriate. |
| `TIDE_RANK_BOARD` | `top` | Maintain an exact bounded top-ten ranking while scanning borrowed rows; avoid a full sort and unnecessary string copies. |
| `TIDE_FISH_RECYCLE` | `on` | Reuse bounded encoded reply buffers and reply-vector allocations across gameplay work. |
| `TIDE_FISH_EVENT_MOVE` | `on` | Move eligible already-encoded fishing frames into empty viewer event buffers. |
| `TIDE_FISH_TABLES` | `on` | Precompute bounded catalog-derived catch/rod formula results with the same RNG draws and integer arithmetic. |

### 4. Browser optimization

The playable client is also optimized independently of the server score:

- Decode complete WebSocket frame streams directly and copy only fragmented tails.
- Decode terrain once into a compact typed array.
- Decode position coordinates once per record and reuse the packet arrival timestamp.
- Use numeric spatial buckets and a fast path for already ordered player IDs during crowd placement.
- Memoize only geometrically blocked placement origins; maintain display-only crowd separation without altering server positions or gameplay.
- Reuse occlusion state maps and avoid redundant alpha, HUD and DOM updates; skip unnecessary work for hidden social panels.

The optional experimental renderer-cache modes are not forced by the production entrypoint. The default client retains its art, animations and gameplay controls.

### 5. Deliberately unselected alternatives

The source retains other A/B implementations for future measured tuning, but the production profile does not automatically enable them. These include explicit AVX-512 or assembly-only AOI dispatch, alternative membership layouts, shared/grouped AOI geometry, incremental grid variants, the INFO cache, queued or synchronous scatter/gather, UDP GRO, reverse recycling rings, additional ring wake/group-send variants, single-writer ACK ownership, and other alternative compile-time layouts.

PGO/BOLT training and the Lean/C formal-rule prototype belong to performance development, not this competition build. They are not used to generate the submitted executable. No experimental speedup is represented as established evidence.

## Validation

**Official score: not yet established for this submission profile.** The combined runtime and build selection is an engineering candidate, not a proven optimum. The next evidence must come from clean Ubuntu compilation, unmodified referee conformance, a ramp, and a full five-minute hold on the official host.

A passing ramp alone is not a capacity claim. Evaluate the hold's p95/p99 jitter, missed ticks, input latency, visibility, bandwidth and drop counts together. For further optimization, investigate the stage responsible for tail-latency spikes before promoting another A/B combination. Keep all game rules intact and treat load-generator voids separately from valid server failures.

The competition infrastructure, reference bot, protocol and score calculation are unchanged. The same server build, code paths and production configuration serve automated and human players. No seed-specific assumptions, bot-only behavior, artificial player caps, visibility reductions or kernel bypass are introduced by this profile.

## License

The server core and transport are adapted from the competition's MIT-licensed Tidepool reference. See [LICENSE](LICENSE).
