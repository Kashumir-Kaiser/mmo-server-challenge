# Million-Pound Fish

A shared-world, top-down fishing MMO inspired by the fantasy of landing impossibly large fish. Begin on foot in the tropical village of Ternhaven, train with fishing masters on four regional islands, build your gear and techniques, and eventually challenge the Million-Pound Leviathan.

## How to play

- Enter a name and explore with WASD or the arrow keys. Use E to interact with villagers, masters, shops and boarding slips.
- Meet Old Tern to start the first-fish quest. Cast from a pier with Space or by pointing at the water. Complete the on-screen timing, memory, knotwork and rhythm checks, then report your catch to unlock the skiff.
- Use I for your pack and quests, K for techniques and loadout, M for the chart, P for nearby crew, and Enter for chat. Q/R/F/T prepare equipped fishing techniques during encounters.
- Sell or harvest catches, upgrade your rod and line, craft specialized tackle and bait, and explore deeper waters. Sail between islands, learn school techniques, complete regional quests and earn boss permits.
- Fish solo, cooperate with helpers or compete for catches. Form parties, join fishing tournaments and guilds, trade nearby, and work toward legendary contracts and mastery achievements. The ocean's rare species, roaming giants, tides and hidden fishing grounds reward exploration.

## Build and run

The submission is self-contained. On a clean Ubuntu 24.04 machine, run the installation script as root. Build and run as an ordinary user from this directory:

```sh
sudo bash install.sh
bash build.sh
HOTSPOT_SEED=42 PORT=7000 bash run.sh
```

The server uses the pinned Rust toolchain and Cargo.lock. The release build enables fat LTO and a single codegen unit. The production executable runs in the foreground, uses UDP on 16 consecutive ports beginning at PORT, and loads terrain.txt. The build also copies the terrain into web/ for the browser client.

The competition's standard WebSocket-to-UDP bridge serves web/index.html and the entry's data directory. For browser play using the organizer's built bridge, start the server as above and run from the challenge checkout:

```sh
TIDE_SERVER=127.0.0.1:7000 ./target/release/tide-bridge \
  --listen 127.0.0.1:8090 \
  --web submissions/million-pound-fish-Kashumir-Kaiser/web \
  --data submissions/million-pound-fish-Kashumir-Kaiser/data
```

Open http://127.0.0.1:8090. The client uses the standard core protocol and reliable extension messages for fishing and other gameplay.

## Server architecture and optimizations

- Rust server with authoritative 20 Hz core simulation, exact terrain-constrained movement, seeded hotspot and core USE rules.
- A separate fishing worker processes ordered gameplay commands using authoritative positions and ticks; inactive encounters do not require continuous polling.
- One shared spatial visibility grid spans the world and UDP ports. Near players are updated every tick; far players are phase-scheduled, with exact 150-unit entry and 155-unit retention radii.
- Position records are encoded once per snapshot, and visible contiguous ranges are reused when building packets. Linux UDP GSO and sendmmsg support batched transmission.
- Dense account rows, compact spatial records, reusable buffers, bounded queues and native SIMD visibility kernels reduce repeated allocation, copying and geometry work. The source also retains selectable alternative implementations for controlled performance comparisons.
- The same production executable and gameplay paths serve bots and human players, without the opt-in local development feature.
- The production launcher selects a fixed scoring-host candidate: four fan-out workers, two grouped UDP receive loops and two asynchronous sender threads; 64-lane AOI batches with runtime ISA dispatch, exact subcell bounds, packed/fused-radix spatial indexing, SIMD/parallel movement, weighted fan-out, validated receive indexing, reusable TX/RX descriptors, bounded sender rings, pooled packet buffers and compact/lazy session and account layouts. See `run.sh` for the complete runtime profile and `build.sh` for the enabled Cargo layout features. Native CPU code generation is performed on the build host without approximate floating-point flags.
- This profile is an engineering selection for the official eight-vCPU Linux machine, not a measured winner. It has not yet passed the combined-feature build, conformance, or official hold; these are required before claiming a score. All optimizations use the same production paths for every player. The organizer's seeds, terrain, protocol and referee are unchanged.
- No prebuilt server binaries, local benchmark results or external benchmark runners are required to build or run the submission.

Official capacity has not yet been measured for this snapshot.

The core and transport are adapted from the competition's MIT-licensed Tidepool reference. See LICENSE.
