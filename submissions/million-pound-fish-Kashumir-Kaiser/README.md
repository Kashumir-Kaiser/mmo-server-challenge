# Million-Pound Fish

A top-down pixel-art fishing MMO on a shared archipelago. You start on foot near the grassy village green of Ternhaven, a single large island in the southeast corner. Complete the first-fish quest to earn your skiff license. Land a catch alone, hire a crew, or challenge another angler for their fish. The Leviathan Trench in the far northwest holds the million-pound fish. The southeastern starter island features irregular coastlines, broad tropical beaches, palm groves and the Windward Highlands. Four central islands host fishing schools: Dragonhook (power), Yin-Yang (control), Jade Current (cooperation), and Stormfang (competition). Each has a named master, distinct residence, five linked story/training quests, three optional side quests and a repeatable commission. The first three main quests unlock fishing techniques, the fourth tests the advanced technique in completed catches, and the fifth grants a permanent regional boss permit. The four regional bosses are explicit three-phase boat encounters, with their own challenge waters, permits, cooldowns and first-clear rewards.

## Play

1. Enter a name and press **Enter**. Meet Old Tern on the southwest village green. Press **E** to accept **Your first fish**, ask for controls, or report a catch for one crafting material and your skiff license. Press **M** to open your explored chart, drag or use the arrows to pan, and use **+ / −** to zoom. Move with **WASD** or the arrow keys. Cast with **Space** from the pier. Find each check as it appears in the scene. Every account shuffles Strike, Memory, Knotwork and Ripple rhythm in four-check bags carried across catches and boss phases, with no back-to-back repeats. Everyone on a line gets the same check and pattern. Use **Space** to strike or **1–9** for memory (Memory accepts numbers only after its pattern disappears and a short recall cue). In Knotwork, drag or tap matching A/B/C endpoints through adjacent cells without crossing; cover all 16 cells. In Ripple rhythm, tap four circles around the scene when their approach rings meet the targets. Knotwork allows 11 seconds; the other checks allow 6 seconds. **Esc** leaves a fight.
2. Press **K** for the skill tree and loadout. During a fishing encounter, the skill circle in the lower-right corner shows focus and equipped techniques; prepare a technique with Q/R/F/T or its button. Press **P** to see the nearby crew. Approach within 40 units on the same layer to join a line. The owner can reserve up to four helper slots through **Invite helper**. Accepting an invitation makes you a helper. Joining an open slot without one makes you an intruder. The standings show each angler's role and contribution.
3. The highest-scoring owner or intruder gets the fish. The owner wins ties, then the earlier joiner. Helpers can outscore everyone and still protect the owner's catch. Other anglers with at least 5% of total contribution earn coins proportional to their share. The server ranks successful checks by recorded duration and quality. Checks must arrive within the common deadline and no more than 12 ticks (600 ms) after the claimed final input. Within this bounded delivery allowance, ranking still uses verified recorded duration and quality. This limits arbitrary backdating, but does not claim to detect all automated inputs.
4. Press **I** to inspect your creel. Press **E** beside the blue-awning pier shop to trade. Choose a specific catch from the paged market creel. **Sell catch** pays its listed coins and **Harvest** grants the listed materials and regional parts. Every transaction is bound to the current creel revision and its selected index; stale or repeated requests cannot consume another catch. Stand still at a market outside encounters to trade. Commission a blank to increase pulling power or a line to survive more misses. Claim after five seconds. Each first upgrade costs one material. Subsequent levels cost 4/8/14 materials and 50/150/350 coins; level 4 and 5 rod power requires quality 100 and 115 respectively. A broken owner's line ends the fight, including the final round. Snapped helpers and rivals cannot receive payout. Ordinary harvests yield up to 20 materials, regional bosses 25, and the Leviathan 40; regional parts are unchanged.
5. Until the first-fish quest is completed, only foot travel is permitted. Earn your skiff license by reporting your catch to Old Tern. Follow the village tracks east to the fishing pier or ferry quay, then press **B** or **E** at a marked boarding slip to launch your skiff, or speak to Captain Orin with **E** and pay 25 fishing coins for an automatic physical crossing to any of the four central islands. The ferry uses ordinary terrain-constrained MOVE and LAYER messages at 100 units/s, not a teleport. Passage tickets survive reconnects within the running server; a paused crossing can be resumed or discarded without a refund. Visit their markets and piers, sail between islands, or use a captain to return to Ternhaven free of charge. The skiff license also unlocks the central islands' separate walking layer. Sail northwest to the Leviathan Trench (center 1050,1050); claim a rod-blank upgrade after the quest to unlock diving with **V**. The ferry does not bypass the voyage to the trench. Ternhaven is continuous walking terrain; all surrounding sea is on the locked skiff layer. No bridges or causeways cross the world. The four central islands use locked layer 3 (land mask `8`, slip mask `A`), preserving free layer 0 on Ternhaven. All allowed terrain/layer states remain connected by legitimate boarding slips. The compass points to the next objective and the local minimap marks your position, other anglers and nearby objectives. Use the pier shop to harvest or sell your catch.

6. On a central island, follow the compass to its master and press **E** to accept the introductory training quest. Complete the objective from a regional pier or a skiff within 900 world units of that island center, then return to that master to claim coins and crafting materials. Press **I → Quests** to check the 44 school and guest quests, objectives, prerequisites, cooldowns, training seals and boss permits. The first three main quests in a school must be completed before its repeatable commission opens (60-second cooldown after each claim). School quest definitions live in `web/quests.json`; objective progress is awarded only on server fishing, harvest, equipment, discovery and technique events. Advanced trials count a technique only if it actually takes effect in a completed regional catch won by the player or by an owner whom the invited player meaningfully assisted (at least 5% contribution). The same technique counts at most once per completed catch. Optional side quests recognize existing atlas discoveries or forged fittings, or require harvesting local fish. New rewards include regional materials and one permanent boss permit per school. No permit is consumed. The challenge waters are marked on the chart south of each local rare shoal; use the separate Challenge button. Ordinary casting never rolls a boss. Each account must hold the matching permit to start or join, and has a 90-second cooldown from entering the encounter. One active fight per regional boss is allowed globally. First-clear rewards are granted once to the surviving winner and surviving qualifying invited helpers if the owner wins. A snapped owner cancels the regional challenge, even on the last round. A standard guard prevents the base miss penalty, not the additional damage from a boss phase. The Leviathan remains accessible under its original rules. Progress is recorded on the server, survives token reconnects during the same server process, and is unaffected by selling catches. No quest rewards change core USE balances.

7. Twenty-one named species use the shared `web/species.json` catalog. Ternhaven and ordinary open water preserve the previous weight and value rolls. Normal catches retain three pulls; hotspot shoal catches scale from three to twelve with weight. Central waters have three local species per school (65/28/7% common/uncommon/rare, or 55/30/15% at a marked rare shoal just east of each central island), weight-scaled fights (common 4–7 pulls, uncommon 6–10, rare 11–15), and rarity-adjusted sale values. Winning a rare regional catch permanently discovers its fitting blueprint for this account; harvesting regional fish yields 1–3 school-specific parts in addition to normal crafting materials. Four optional regional fittings can be forged instantly at their home workshops for 150 coins, six ordinary materials and five regional parts after discovering the corresponding rare species and upgrading the relevant rod component. Only one is equipped at a time; swap at any market while not fishing. Dragonbone Reel adds a pull on quality 120+; Mirror-Pearl Guide absorbs the first line-damage penalty per encounter (not a clean-check credit); Jade Crew Harness boosts helper score by 20%; Storm-Spine Grip boosts owner/intruder score by 15% at quality 100+. The original check verifier, winner eligibility and core USE balances are unchanged. Species discovery, parts and blueprints survive account-token reconnects. The million-pound fish remains unchanged.

8. Twelve school techniques use `web/skills.json`. Quest IDs 1–12 unlock the corresponding technique; a free slot is filled automatically. The quest journal groups main stories, optional side quests and commissions; the master dialogue shows chapter-specific briefing and completion text. Open the skill tree with **K** to review all four schools and configure the four slots outside fishing encounters. During fishing, **Q/R/F/T** or the corresponding wheel buttons prepare a technique before submitting the check. Numeric keys remain dedicated to memory checks. Each encounter starts with 60 focus (maximum 100), a verified hit restores 15, and one equipped technique can be prepared before submitting each round's check. Cooldowns, streak requirements, owner/helper/intruder role restrictions, guard consumption, and all bonuses are server-authoritative. Focus and cooldowns reset with a new encounter, not between boss phases. Skills never validate a failed input or erase recorded quest misses, and cooperative boosts exclude intruders. Existing catch winner rules and the core protocol remain unchanged.

**Haul bait** plays the core USE action. Its balance is the lifetime sum of bait rewards for this connection. Fishing cash, equipment, catches and cultivation records use an in-memory account restored by a browser token while the server is running. A server restart begins a fresh world.

## Build and run

From this entry folder, run `sudo bash install.sh` on clean Ubuntu 24.04, then run the following as a normal user.

```sh
./build.sh
PORT=7000 HOTSPOT_SEED=42 ./run.sh
```

The entry builds with Cargo.lock, serves UDP on 16 consecutive ports and uses the committed terrain.txt. The build copies that map into web/ for the Canvas client. To change the islands and surrounding terrain, edit `tools/map.py` or `web/central-islands.json`, run `python3 tools/map.py`, and rebuild. The central map, renderer, and server port positions share the JSON definitions.

For local browser play, run the organizer's bridge from a second shell. The example assumes its release binary has been built in the challenge checkout.

```sh
TIDE_SERVER=127.0.0.1:7000 ../../target/release/tide-bridge \
  --listen 127.0.0.1:8090 --web web --data data
```

Open http://127.0.0.1:8090. The client speaks length-prefixed binary frames over same-origin /ws. Game commands and events are UTF-8 JSON on reliable extension opcodes 0xB0 and 0xB1.

## Local developer sandbox

Run `bash dev.sh` from this submission directory, then open **http://127.0.0.1:8091**. The script starts a separate loopback-only UDP server on ports 7100–7115 and the local browser bridge, building the latter if needed. Ctrl+C stops both. The normal `build.sh` and `run.sh` are unchanged, and the developer executable is built into `target/devtools`, not the scored executable directory.

New sandbox accounts receive 1,000,000 coins, 10,000 materials, 1,000 parts of each region, level-5 blank and line, all 12 techniques, all 4 fittings and blueprints, all 21 fish discoveries and one sample of each fish, Immortal rank, all completed quests and boss permits, first-clear records and the endgame title. Repeatable commissions are immediately available. Reconnecting does not replenish or overwrite a previously selected preset.

The DEV menu offers Everything (replace/replenish the test account), Funded progression (licensed skiff and supplies, but normal school and gear progression), Fresh start (only at Ternhaven on layer 0), Reset bosses (clear regional first-clear records and cooldowns), and jumps to all five islands, four challenge waters and the Leviathan Trench. Debug jumps still require unlocked layers and valid destination terrain, and cancel active passage tickets. The Movement speed selector offers 1×, 2×, 4×, 8× and 16× manual movement on all unlocked layers. The local server repeats the standard terrain-checked step, rather than skipping cells. Paid ferry tickets retain 1× navigation speed; reconnecting resets the multiplier. All data is temporary and local; the normal fishing verifier, core USE balance and movement remain unchanged in normal builds.

`bash dev.sh --server-only` runs only the dev server; `DEV_PORT` and `DEV_WEB_PORT` override the isolated default ports. The optional developer feature requires an explicit `--dev --bind 127.0.0.1` and rejects public binds; normal binaries do not deserialize developer operations. Run `cargo test --release --locked -p tide-server --features devtools --target-dir target/devtools` for the feature-specific tests. Never use this build for competition checks or hold benchmarks.

## Server design

- The Rust simulation owns movement, layer permissions, USE balances and the seeded hotspot. Fishing runs on a separate worker. The simulation delivers commands in order with their authoritative position and tick. The worker sleeps between inputs and round deadlines. Commission completion is evaluated on claim.
- One visibility grid covers every layer and port. Sort subjects by stable ID phase, cell row and column. Every tick scans the 50-unit near ring in all four phases and the far ring in one phase. Membership uses permanent player IDs, with exact 150-unit entry and 155-unit retention radii. Phase membership survives movement between cells.
- Encode the 13-byte position records once in grid order. Each viewer collects contiguous ranges. The packet builder copies those ranges directly into its reusable UDP GSO buffer and uses sendmmsg to batch clients. INFO and LEAVE take the reliable lane. STATE and TICK_END use the unreliable lane with TICK_END last.
- The same build handles browsers and bots. Nearby players discover active anglers through ordinary STATE flags. Fishing events go to their participants and invitees. Bait hauls need only the core RESULT. The tick log reports fan-out p99, candidate visits, bytes per player and UDP send drops.

## Character cultivation

Open **I → Angler** to inspect your account's cumulative fishing XP, rank, personal catch record and invited crew record. XP is credited only on a completed catch, with a verified contribution; surviving non-winners need at least 5% of the final score. First personal species discoveries grant 50% extra XP. Invited helpers who meaningfully assist a winning owner can qualify for catch-weight requirements. Losing rivals receive share XP but do not advance the crew weight record. Rank breakthroughs are explicit, sequential, require both the listed cumulative XP and a qualifying weight, and are available while stationary outside an encounter. XP is not spent. Each breakthrough grants three allocatable attribute points (24 total, eight per attribute). Strength adds one pull per four points at verified quality 110+; Control adds 3% contribution per point; Endurance adds one line damage capacity per four points; Focus adds three starting focus per point and one extra recovered focus per two points, capped at 100; Luck shifts one percentage point per point from common to rare fish on the owner's regional casts, never affecting open-water or core USE odds. Allocate while stationary outside encounters; refund freely at a market or village head. Build revisions prevent stale or duplicate changes. The Everything dev preset leaves all 24 points unspent for testing distinct builds. School mastery follows in the next pass. See [progression.json](web/progression.json) for the shared tuning.

## Verification

The [Stage 1 progression baseline](docs/progression-balance.md) documents target milestones, expected catch effort, gear costs and boss resistance. These are analytical targets pending fresh-account and multiplayer playtests.

```sh
cargo test --release --locked
node tools/check-parity.mjs
node tools/check-starter-map.mjs
node tools/check-central-layout.mjs
node tools/check-quest-dock.mjs
node tools/check-masters.mjs
node tools/check-master-quests.mjs
node tools/check-species.mjs
node tools/check-fittings.mjs
node tools/check-skills.mjs
node tools/check-bosses.mjs
node tools/check-ferry.mjs
node tools/check-art.mjs
../../target/release/tide-bot --port 7000 --seed 42 --terrain terrain.txt --mode check --count 200 --secs 120
```

Rust and JavaScript consume the same replay vectors. The Rust suite covers phase crossings, slot reuse, layer-independent visibility, reservations, departures, core movement, and UDP reassembly. For the opt-in packed-copy versus scatter/gather loopback comparison, run `cargo test --release crowded_snapshot -- --ignored --nocapture`.

For multiplayer acceptance, use a locally running bridge with Python 3.11+ and the websockets 16 package. Run `python3 tools/bridge_smoke.py ws://127.0.0.1:8090/ws`. It connects ordinary players until a group shares a pier, tests a helper, an intruder, a protected party and duplicate submissions, then crafts, dives, lands the boss, reconnects and sells it. Use a fresh local server for this scenario.

### Local measurements

These measurements predate the Ternhaven / locked-skiff terrain overhaul. Re-run official conformance and hold tests before treating them as current.

With the server and the official load generator sharing a two-vCPU quota, the seed-42 ramp passed both tested steps (1,000 and 2,000). A fresh server then passed the full 300-second hold at 2,000. Tick jitter was 11 ms at p95 and 40 ms at p99. The referee reported 100.000% visibility across 13,796,912 checks and 11,995 bytes per player per second during the hold. Its whole-run bandwidth tie-break was 10,682 bytes per player per second. The local ramp was capped at 2,000. Official hardware capacity and leaderboard placement remain unmeasured.

On the packed-copy microbenchmark, one dense snapshot selected 599 records in 59 spans from 4,096 players. Sending the same packet payloads twice per strategy took 13.6–18.2 ms with bulk copies and 18.1–18.2 ms with scatter/gather on loopback. The entry uses the packed path with UDP GSO.

The server transport and core rules are adapted from the challenge's MIT-licensed Tidepool reference.

### Regional challenge rewards

| Challenge | Weight (lb) | Base phase pulls | Sale value | First-clear bonus |
|---|---:|---|---:|---|
| Horned Dragon Carp | 10,000 | 16 / 20 / 24 | 2200 | 200 coins + 8 regional parts |
| Twin-Soul Koi | 12,000 | 18 / 24 / 26 | 2500 | 220 coins + 8 regional parts |
| Jadeback Guardian | 15,000 | 20 / 26 / 30 | 2800 | 240 coins + 8 regional parts |
| Thunderjaw Shark | 18,000 | 22 / 28 / 32 | 3200 | 260 coins + 8 regional parts |

Bosses use the existing verified checks, not a separate action-combat protocol. They drop six regional parts on harvest in addition to normal materials. Clearing all four is not required to enter the Leviathan Trench. The Leviathan now has 24/32/40 base pulls, unchanged sale value and three phases. Its full mechanical redesign is reserved for the endgame pass.

### Visiting anglers

Four guests at existing reachable island homes offer eight optional quests, separate from the 36 school quests and all required progression. Fishing Emperor He's Mountain Road Trial unlocks an 85-coin supply pack (two ordinary materials and two Dragonhook scales; no blueprint). Each purchase requires the current server-confirmed order number. Immortal Beiming's hidden quest recognizes all four boss clears, even if earned before accepting, plus discovering the Leviathan; its completion grants the Four Tides Adept title in the journal. Ji Bochang offers voyage preparation and Diao Buqun offers fixed record challenges, not NPC-versus-player combat. All guests use the existing quest engine and do not affect the core simulation.

The guest stories appear in the existing quest dialogue and ledger. Guest residences have distinct cached pixel art, and the hidden story is not listed while locked. The NPC sprite atlas is now 256×352 (352 KiB raw RGBA); its canvas count is unchanged.

Ferry ticket purchases and arrival acknowledgements use monotonically increasing order IDs. The fishery worker never modifies a player's coordinates. The browser navigates legal terrain and switches layers only at compatible cells; manually sailing remains free.

### Release validation

From the submission directory, run `sh tools/check-release.sh` (Node.js 22+, installed Rust toolchain). This runs all JavaScript regression scripts followed by the locked release Rust tests. Optionally pass the URL of a fresh locally running bridge to also exercise the multiplayer smoke scenario. The smoke test now validates physical ferry travel, ticket idempotence, destination acknowledgement and the normal movement speed bound. Official conformance and hold measurements must still be run using the organizer's bot; earlier performance results do not establish the expanded game's current score.

### School settlement art

Four distinct terrain-linked settlements now have school-specific courtyard mosaics, roof silhouettes, gardens, solid landmarks and vegetation. Additional plot and feature cells are shared by `map.py` and the browser; NPC stands, ferry ports and fishing piers remain in their previous positions. Props and architecture use one fixed shared environment atlas, without new server-side NPC simulation.

The ocean contains 83 navigational rock formations and submerged reef shelves, with wider moving swells, cloud shadows, drifting clouds and offshore bird flocks. Paid passages use a distinct passenger ferry sprite shared through a spare game-defined player flag; water legs are shortened with clearance-tested diagonal routing. The competition fixes movement at 100 units/s, so the journey is not an instant fast travel mechanic.

Dialogue portraits are now dedicated 64×72 busts for the eight named NPCs and seven town occupations, with two expressions each. The portrait atlas and environment atlas are fixed-size caches; no additional per-frame sprite generation occurs.

Run `node tools/check-environment.mjs` for scenery raster bounds, landmark collision, all ferry sprite orientations and cloud/bird motion. The ferry crowd-layout search expands only when a passenger ship is visible.

Ternhaven uses one authored town plan (`web/starter-town.json`) rather than cloned villages. Twelve spawn slots surround the civic square; the beginner fishing pier is at row 305 and the separate ferry quay is at row 330. Houses face connected roads; civilian routes follow roads. The server and client share the location catalog. Existing school and quest IDs are unchanged.

Connected ocean rocks and mountain summits use a component-wide terraced elevation field, projected caps and separately shaded vertical faces at multiple heights. Submerged reefs have muted relief and irregular outlines. The indexed component raster cache retains at most 12 formations; terrain chunks remain cached and collision masks are unchanged. The four schools have 639 linked path cells and 68 connected frontages; incompatible trees, houses and landmarks were relocated. The starter island now has 18 distinct NPCs, including four children, gardeners, orchard workers, a carpenter and a retired sailor. Civilian movement is deterministic cosmetic animation, with five additional silhouettes and 10 additional portraits, not server-simulated entities.

School buildings now have seven function-specific silhouettes per region, plus eight bespoke residences for the masters and guests. Their original blocked plots and south entrances are preserved. All 36 building sprites share the existing environment atlas; no additional canvases or network entities are introduced.

Ternhaven cottages use four different roof and body shapes (family cottage, narrow townhouse, orchard home, raised fishing cottage). Their existing plots receive neighborhood-specific palettes and yard details; storage clutter is limited to the waterfront and orchard work areas. Night window lights use the same sprite window coordinates. No new sprite slots were needed.

Vegetation uses the original solid tree and palm cells, with varied root positions, canopy dimensions, paired palm stems, twelve school tree silhouettes and three village tree profiles. Coherent ground vegetation fields produce clearings, ferns, leaf litter, coastal grasses and highland scrub without adding collision blockers. Overhanging crowns are indexed in every intersecting chunk and deduplicated per frame, without loading extra terrain canvases. The environment atlas dimensions and terrain mask are unchanged.

Ternhaven civilians now follow precompiled, deterministic occupation schedules using their original road routes and interaction anchors. Villagers pause to sort goods, water plants, work with tools, rest, play, and fish from the beginner pier; Finn and Poppy share a synchronized ball-play stop. Fixed merchants and ferry captains retain their existing interaction positions. Small pixel tool animations reuse the original body sprites, without extra atlases, persistent state, or server entities.

Environmental motion shares a continuous world-space wind field: tree crowns bend while trunks stay anchored, school banners deform around their poles, and chimney smoke and incense drift with the gusts. Garden insects become fireflies at night, ornamental ponds have small expanding ripples, and navigation buoys bob in verified open-water cells beside the quays. A sparse static anchor index spans chunk borders and deduplicates visible effects; there are no extra atlases, particle pools, server objects or per-frame terrain scans.

Directional sunlight now casts height-dependent, pixel-aligned ground shadows: broad roof silhouettes, branched tree and palm crowns, smaller character shadows, and tapered rock relief shadows. Sun direction advances through the existing cosmetic day, with long shadows at dawn/dusk, short ones near noon and only contact shadows at night. Static casters are indexed once; a union raster is cached on each existing terrain chunk per quantized sun phase, with no extra canvas or persistent shadow particle state. Rock shadow heights use a coarse perimeter/elevation proxy and leave the baked rock surfaces intact. Surface shadows are disabled underwater.

Cosmetic regional weather is driven by deterministic, interpolated world/time fields. Clear skies, overcast fronts, rain, sea fog and thunderstorms change cloud opacity, sunlight, wind-driven scenery, sea crests and rain impacts. Rain uses a bounded world-space lattice (at most 96 visible streaks), with at most 36 cached open-water impact rings per frame. Fog and soft infrequent lightning remain below the gameplay labels/UI. Surface weather is not rendered underwater. F2 offers local weather previews that reset on disconnect; no server commands, gameplay modifiers, new canvases or per-frame terrain reads are introduced.

Water reflections use the actual skiff/ferry atlas colors and reversed, vertically compressed pixel bands; exposed ocean-rock reflections sample the existing landform raster, while pier piles and channel buoys add small material-colored reflections. Shared wave distortion and weather-dependent opacity break up the reflected silhouettes. Cached, merged water-only clip rectangles exclude land, reefs' solid neighbors, docks and boarding slips; the reflected pass runs before the depth-sorted actors and is disabled underwater. Sun glints follow the sun and weather. Budgets: 32 static anchors, 64 glints, 24 boat reflections per frame, no new canvases, framebuffer readback or server state.

Ternhaven's rural landscape replaces its masonry spawn plaza with a grassy village common and worn connecting tracks. Wide cart lanes and narrow footpaths share matching connections; slight bends and irregular grassy verges break up the grid. Contiguous vegetable fields, kitchen gardens, household herb beds, flat net-drying mats, timber work areas and washing spots occupy existing safe walking cells. Salt-weathered cottage materials, shingle detail and mixed flower beds reinforce its fishing-village identity. Building positions, NPC routes, collision and canvas/atlas counts are unchanged.

The HUD and fishing journal use the village's actual landmarks rather than city-like ward names. Cultivated rows retain plants across tile seams.

Ternhaven has household-scale domestic life: three chicken flocks, five cottage cats, three village dogs, and wind-driven clotheslines and hanging net racks located in the matching washing and fishing yards. Animals follow prevalidated local routes, peck, sit, sniff and settle at their home anchors at night; daily routes are continuous across dawn/dusk. The sparse chunk index culls and deduplicates these depth-sorted cosmetic effects. No additional collision, canvases, server entities or gameplay state are introduced.

Final rendering consistency pass: static scenery has a world-space visibility index independent of terrain-canvas residency. Roofs, canopies, harbor lamps and their light extents remain visible across chunk borders without additional chunk allocations. NPC road cells are validated once; offshore bird search matches the actual viewport. Empty shadow chunks share an empty raster, and cached coalesced lamp-light spans reproduce the same pixel silhouettes with fewer rectangle calls. Contact shadows use non-overlapping bands to avoid an artificially dark center.

Starter shore fishing is available from dry beach cells with two adjacent open-water cells in a valid cast direction. The generated row-major shore list is shared by the client and server; dock and slip channels remain excluded. All three village heads can accept and redeem the same first-fish quest, with no change to license gating, fish probabilities or payout rules. The bobber and hooked fish are aimed toward the actual water instead of a fixed southeast offset.

The three villages now have continuous packed-earth market forecourts, distinct shared greens, market shoppers and additional work schedules. All cultivated patches receive safe pedestrian tracks to their nearest lane, without changing collision. Forest influence is baked into world-space ground colors, leaf litter and understory, with no additional canvases or animated terrain cost.

Native 40x52 forest sprites replace enlarged garden crowns: broad banyan, narrow ironwood and layered hardwood. Seven role-specific service buildings use taller native facades, with additional elder-house palettes and matching culling, lighting and shadows. Every starter dock now has navigation buoys where open water permits and piling reflections. Collision and canvas dimensions are unchanged.

The starter island's open beaches and forest margins have local wildlife: crabs, sandpipers and rabbits use prevalidated short routes and disappear into their resting places at night. The four quays use role-specific edge details, with uninterrupted clear walking lanes and unobscured boarding markings. All new terrain artwork is chunk-cached, and animals are spatially indexed cosmetic sprites with no extra networking or simulation.

Exploration chart now depicts forest cells, houses and markets and marks discovered village heads, market keepers, ferry captains, piers and boarding slips. Starter-island objective guidance follows validated walking corridors and selects the shortest grid route to a suitable local service. Four lazy multi-source distance fields share one terrain scan; there is no per-frame path search or server authority change. Fog and exploration saves remain isolated by token.

Highland texture transitions: normal ground and beach are painted before elevation-dependent shading. The opacity comes from interpolated height, including adjacent zero-height cells, rather than switching whole tiles to gray soil. Existing relief silhouettes, collision geometry, coast atlas and chunk cache are unchanged. The ground-blend regression samples material transitions on all five landmasses.

Shoreline composition uses translucent cached coastline pixels, blended sand over continuous relief, and a visual shore-distance field independent of ridge and village thresholds. The composite regression tests shoreline pixels at the former opaque cutoff and across tile joins. Sand grain and shells fade into the underlying material. No collision or canvas allocation changes.

Seagull polish: eight-direction, native pixel flight art with separate glide, bank, tuck and wing-stroke silhouettes is baked into the existing atlas. Independent flight rhythms replace synchronized flapping. Quiet beach landing sites and nearby dive points are prevalidated on all five landmasses; coastal gulls rest, preen, peck, launch, glide, dive, float with water ripples and return to shore. Grounded birds are depth-sorted with scenery. All motion is cosmetic, spatially culled and stateless, with no warm terrain reads or extra network messages.
