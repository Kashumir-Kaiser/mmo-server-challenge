# Three fishing grounds and the adaptive server

## Play

Start in a skiff. Stop and press **E** to talk to Old Tern by radio. Accept the first catch, cast with **Space**, then call back to turn it in. Walking into water launches the skiff. Sailing onto a dry deck or beach puts you on foot. Landmarks and trees have no collision. The first catch and a rod blank upgrade unlock diving in marked waters.

On compact screens tap **Fleet guide** or **Report catch**. Other travel actions remain under **More**. Remote names favor the selected angler, then active anglers and party members. A label stays visible while its box fits and no higher priority name needs the space. The three-name compact and eight-name desktop limits affect labels only. The stacked count includes only portraits that could not be placed.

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

The survey starts each port’s tie cursor at its index modulo four. For 16 first arrivals this gives four per phase after the initial full view. Only the age-four frame gets dense historical bounds. Shorter histories use a continuous-identity and motion check, then exact slot lookups where needed. At 22,000 players that changes the historical bounds pass from 88,000 visits to 22,000. Current publication, motion bounds, retirement and exceptional lookups still cost time.

The six-worker planner tries prefix handoffs on the four most expensive ports even when whole ports alone fail the balance gate. Each prefix flushes before the suffix starts. A second joined pass finishes any waiting suffix. A split must save more than 4% in the cost model. For eight workers the opposite-rank pairing supplies an incumbent. The lower bound also considers the cheapest possible triple. Mixed transports and rejected port plans retain spatial scheduling.

In burst or recovery, a six-worker run can win against eight by more than 4% on the same phase. The comparison expires after 32 ticks and requires bytes, candidate counts, population and input event counts within one eighth of their larger values. An overrun, surge or input processing above 5 ms disables that override. These are tunable heuristics.

## Linux output

With 16 ports, eight available workers and zero legacy asynchronous senders, TIDE_PORT_PIPELINE=on allows short trials after two fanouts of at least 39 ms. Trials compare against the four pre-trial phases and stop on a workload mismatch, transport failure, excessive waiting, loss of the whole-port plan or no elapsed-time gain. Output timing includes the drain. A four-tick success can extend up to 32 ticks. Inline is the initial path.

Two writers serve alternating ports. Producers serialize into 64 reusable blocks with 22,937,600 bytes of payload capacity plus metadata and descriptors. Publication transfers ownership of bytes. Each round-robin turn makes at most one nonblocking call with at most 40 datagrams. Only the accepted prefix advances. A GSO rejection switches that port to plain UDP. Transient errors allow four retries. Exhaustion counts the remaining datagrams of the failed message as transport loss. Unrepresentable views above 255 segments are logged separately and keep their pending reliable frontier.

A producer waiting for a free block or the thread completing fanout can acquire an idle port and continue its FIFO. All paths use the same exclusive turn, front block and retry offset. The retirement count reaches zero only after the final references are released. No backend switch occurs while work remains. A thread stopped inside a critical section or system call can still delay completion. An unlimited stall cannot have a finite deadline guarantee.

TIDE_FANOUT_COUNTERS=1 enables sampled controller and service diagnostics. The service model projects the last four offered workloads at 78,125,000 and 250,000,000 bytes per tick. These hypothetical budgets exclude protocol overhead below UDP. Kernel acceptance, model debt and client release jitter are different measurements. The controller uses phase history and conservative thresholds. It does not guarantee a faster plan on a particular host.

## Reproduction and limits

- Run `python3 tools/map.py` to regenerate the surface and coast data. Run `python3 tools/verify-current.py` for the independent map, packet, port rotation, split permutation and pooled jitter checks.
- Run `sh tools/check-release.sh --client-only` for client checks. The radio regression covers 9,514 starter-site and quest-state combinations. The 350-peer scene checks label bounds and counts on five canvas sizes. Canvas assertions do not verify CSS in a real mobile browser.
- `sh tools/verify-core.sh` includes Current.lean alongside the existing proofs. The lemmas concern mathematical models under their hypotheses. They do not verify the Rust compiler, scheduler interleavings, trigonometric library or hardware.
- The all-near 22,000-person case requires at least 6,430,776,000 application bytes per tick even with established names. A fresh full roster can exceed the 255-segment limit. No performance claim for 22,000 connections follows from the layout.
- Measure p95 and p99 with the actual referee. The synthetic 81/111 ms comparison illustrates how reordering can raise jitter without raising total work. The map, worker thresholds and queue backend are candidates pending workload measurements.
