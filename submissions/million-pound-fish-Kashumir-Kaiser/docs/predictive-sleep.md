# Predictive subsystem exclusion — optimization branch experiment

The official core referee exercises MOVE, USE, LAYER and visibility, not
extended fishing/equipment commands. The existing Fishery worker processes
only input batches and active-round deadlines; its existing deadline wheel
is sufficient for those active rounds. Idle inventories, shops, equipment,
quests and commissions already require no per-player tick. Do not add
distance polling or wake timers for them.

## A/B switches

- TIDE_INTERACTION_MAP=off (reference), on (conservative static rejection).
- TIDE_SIM_ITER=sleeping (new alternative to adaptive/active). The authoritative
  direction and sequence remain intact; a bit-identical position after a
  movement step removes the slot from the active mover set. A changed
  direction or layer wakes it, and disconnect/reuse clears membership.
  Compiled devtools builds select ordinary active iteration instead.
- The existing threshold profile remains unchanged. Use explicit overrides
  in run.sh or tools/bench.py; test each independently and then together.

The map contains 640,000 16-bit masks (1,280,000 bytes). Four bits represent
potential fishing, market, starter head and ferry port, rather than
duplicating the same market gate into many action bits. Boundary cells
are over-included. Water/depth fishing remains conservatively possible
and existing dynamic checks still run. Exact market, shore, port, quest,
account and inventory rules decide all positive candidates. Unknown or
out-of-range coordinates fall back to reference checks.

The optional distance certificate uses four capped byte fields, 2,560,000
additional bytes before linker elimination. A cell at Chebyshev distance
d has at least max(0,d-1)*25 units of separation along an axis from a
possible cell. With a conservative six-unit/axis/tick envelope, the floor
of that distance divided by six is an early wake horizon. The generator
validates source zeros and local adjacency bounds. The runtime helper is
not attached to per-player timers: doing so would create work for idle
systems that already sleep. A future polling consumer must invalidate on
layer, teleport, speed and catalog changes; never trust the client position.
A real pathfinder is not required for a lower bound; obstacles only lengthen
travel. A percent of an approximate route is not a valid proof.

Movement sleeping is a fixed-point optimization for immutable terrain,
not a speed/teleport detector. Server-owned movement already uses normalized
directions and authoritative positions. Future discontinuous movement must
explicitly rearm the affected slot. The floating-point movement proof
obligation and the native/catalog refinement are not discharged by Lean.

Also skip global shoal distance computation for actions that cannot use it.
No game response, RNG draw, authorization, visibility, tick rate or wire
contract is intentionally changed.

## Verification

From the submission directory:

    sh tools/verify-core.sh
    cargo test --release --locked -p tide-server
    TIDE_INTERACTION_MAP=on cargo test --release --locked -p tide-server

Run the official-equivalent private hold with threshold overrides:

    python3 tools/bench.py --mode hold --count 16000 --secs 300 --profiles threshold --setting TIDE_SIM_ITER=sleeping
    python3 tools/bench.py --mode hold --count 16000 --secs 300 --profiles threshold --setting TIDE_INTERACTION_MAP=on

Compare identical counts/seeds/server resources, including total tick and
input p99, fanout p99, TX drops, visibility, movement compliance and
actual wire traffic. This is unbenchmarked; no 16k/20k capacity claim.
The spatial gate is expected to help extension workload, not official
core-only load. No new per-player state or timer is allocated.
