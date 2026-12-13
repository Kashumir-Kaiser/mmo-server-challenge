# Three fishing grounds and the adaptive server

## Play

Start in a skiff. Stop and press **E** to talk to Old Tern by radio. Accept the first catch, cast with **Space**, then call back to turn it in. Walking into water launches the skiff. Sailing onto a dry deck or beach puts you on foot. Landmarks and trees have no collision. The first catch and a rod blank upgrade unlock diving in marked waters.

Open **M** and choose **All grounds** to see all three platforms. **Track frenzy** uses the announced event center. The 200-unit ring can extend past the edges of a platform. Fishing inside the ring works in an ordinary skiff. **B** anchors within a 100 × 100 berth, letting you move around it and fish without drifting off it. **B** again casts off.

| Ground | Center | Visual guide |
| --- | --- | --- |
| Lantern Shoal | 1625, 4775 | Golden lanterns and net |
| Glasswater Station | 4625, 4775 | Cool twin markers |
| Marlin Exchange | 7625, 4775 | Coral pennants and scales |

## World and protocol

The generator produces one 400 × 400 grid. The server build checks every physical bit against the material map. Surface travel remains on layer 0. Anchors use free layer 1 only on 48 cells. Layer 2 requires diving permission. Ground type and travel animation come from the position. TICK_END reports physical layer separately from the low two flag bits used by fishing and art. There is no client detection or scripted event seed.

Starter spacing applies to distinct sites in one shuffled list before reuse. The 1,437 / 1,887 / 1,433 sites are alternatives around the current site, with overlapping sets. They cannot be added together to calculate global capacity. An eight-choice load check favors quieter areas. Position updates, departures and reconnects update the live counts. The center displacement bound allows repeated centers. No route bound guarantees a time of arrival for players.

## Scheduling

The threshold profile starts up to eight Rayon workers. With TIDE_CURRENT=on the adaptive scheduler normally uses six, prepares on ticks 1196–1199 and escalates for at least 700 ticks after each relocation. A live surge can override the clock. Recovery requires eight quiet ticks. The planner computes lower and upper near-pair counts from actual occupied boxes. It refines at most 512 ambiguous heavy pairs per tick. Membership checks continue independently. The shared survey has a 128-window limit and always falls back on uncertainty.

Balanced UDP workloads can use whole ports or a six-way plan with four prefix handoffs. Each prefix flushes before the suffix can start. If a suffix is still waiting at the first join, a second joined pass completes it. A six-way cut must save more than 4% in the work model. Mixed transports and unbalanced ports use spatial workers.

On Linux with 16 ports and no asynchronous senders, TIDE_PORT_PIPELINE=on permits short trials after two expensive fanouts. Two FIFO writers share 64 fixed-capacity blocks with 22,937,600 bytes of payload capacity, plus descriptors, allocators and temporary packing buffers. Publication copies owned bytes. Both writers must acknowledge the end of a tick before a backend change. A stalled writer can still delay a tick. Kernel refusals after bounded retries are counted as drops. OS acceptance does not certify client receipt.

TIDE_FANOUT_COUNTERS=1 enables sampled controller and service diagnostics. The service model projects the last four offered workloads at 78,125,000 and 250,000,000 bytes per tick. These hypothetical budgets exclude protocol overhead below UDP. Kernel acceptance, model debt and client release jitter are different measurements. The controller uses phase history and conservative thresholds. It does not guarantee a faster plan on a particular host.

## Reproduction and limits

- Run `python3 tools/map.py` to regenerate the surface and coast data. Run `python3 tools/verify-current.py` for the independent finite checks, segment floors and pooled jitter replay.
- Run `sh tools/check-release.sh --client-only` for client checks. The 350-peer scene checks label bounds and counts on five canvas sizes. Canvas assertions do not verify CSS in a real mobile browser.
- `sh tools/verify-core.sh` includes Current.lean alongside the existing proofs. The lemmas concern mathematical models under their hypotheses. They do not verify the Rust compiler, scheduler interleavings, trigonometric library or hardware.
- The all-near 22,000-person case requires at least 6,430,776,000 application bytes per tick even with established names. A fresh full roster can exceed the 255-segment limit. No performance claim for 22,000 connections follows from the layout.
- Measure p95 and p99 with the actual referee. The synthetic 81/111 ms comparison illustrates how reordering can raise jitter without raising total work. The map, worker thresholds and queue backend are candidates pending workload measurements.
