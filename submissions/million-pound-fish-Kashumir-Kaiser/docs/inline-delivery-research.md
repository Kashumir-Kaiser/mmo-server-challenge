# Fan-out delivery experiments after official run 48703904616

Research only; no result claimed. Official 10k hold failed latency (433 ms p99); zero ENA allowance exceedances and zero dropped connections. Preserve referee, protocol, gameplay, terrain and competition operations. The existing threshold default remains the control.

## Implemented

- Runtime TIDE_TX_BATCH_WIDTH (1..64, default 32); descriptor control and grouped failure boundaries use u64. Storage/recycling ceiling is now 64, including for the 32-entry control. This is not an identical historical binary control.
- TIDE_TX_BATCH_BYTES (0 disables, up to 4 MiB): flush FIFO prefix before exceeding byte budget, or immediately at count/byte limit. Oversized indivisible message is transmitted alone; no truncation or new drop policy. Scatter bytes conservatively use segment count times DGRAM_MAX, contiguous bytes exact. Grouped async sends honor both limits.
- TIDE_TX_INLINE_SNAPSHOT=on with TIDE_TX_QUEUED_SCATTER=on allows existing immutable snapshot ownership and batched scatter in inline mode instead of requiring asynchronous senders. Shared record ownership and fallback remain unchanged.
- Port flush tolerates an unallocated socket queue (immediate-only send or no queued output).
- TIDE_PORT_COST=elapsed sorts ports by the previous same-phase measured duration, including synchronous flush, scaled for current population. Cold ports use a 2us/viewer estimate; this is a heuristic, not an optimal schedule theorem. Default work mode remains available.
- Lean model covers byte budget admission and FIFO partition, and conditional job membership under permutation. Native tests cover upper-half descriptor bits, failure boundary bit 63, and budget grouping. Proof/native checks are intentionally left to the user.

## Isolated profiles

| Profile | Change |
|---|---|
| threshold | existing 4 workers, 2 senders control |
| threshold-inline | port-phase, inline sends, unpinned, 32 messages |
| threshold-inline-wide | inline + 64 messages |
| threshold-inline-bounded | wide + 256 KiB budget |
| threshold-inline-measured | bounded + elapsed same-phase sorting |
| threshold-inline-history | measured + existing historical survey |
| threshold-inline-snapshot | measured + owned batched scatter |
| threshold-inline-copy | measured + contiguous shared body copy |
| threshold-async-wide | control + 64 messages |
| threshold-async-bounded | async wide + 256 KiB budget |

Historical survey uses a different visibility scheduling/retention implementation; do not promote without referee conformance and human-client checks. It is not proven equivalent to the default hysteretic path. The byte target is an experimental choice, not a measured cache optimum.

## Local user commands

From submission directory (build with your usual procedure first):

~~~sh
git switch optimization
git pull --ff-only origin optimization
cargo check --locked -p tide-server
(cd verified && lean Fanout.lean)
cargo test --release -p tide-server byte_limited_batches
cargo test --release -p tide-server grouped_failure_boundary
cargo test --release -p tide-server elapsed_cost_scales
python3 tools/bench.py --list-profiles
~~~

Use your existing referee binary. A/B on a separate server/load-generator pair when possible. On a shared machine generator voids are inconclusive. Example local diagnostic, with worker counts explicitly matched:

~~~sh
python3 tools/bench.py --mode check --count 200 --secs 120 --seeds 739538577 --profiles threshold-inline threshold-inline-wide threshold-inline-bounded threshold-inline-measured threshold-inline-history threshold-inline-snapshot threshold-inline-copy --workers 6 --senders 0
python3 tools/bench.py --mode ramp --ramp-start 8000 --count 12000 --step-secs 60 --judgment-window 45 --seeds 739538577 42 --profiles threshold-inline threshold-inline-wide threshold-inline-bounded threshold-inline-measured --workers 6 --senders 0
~~~

Compare inline vs async using their respective default sender counts (omit --senders), and repeat with workers 4, 6, 8 as host capacity permits. Separate diagnostic runs with TIDE_FANOUT_COUNTERS=1 from uninstrumented scoring runs. Compare 128/256/512 KiB budget with --setting TIDE_TX_BATCH_BYTES=...; record send service, fan-out, work overrun and referee p99. No change to organizer ops. Full five-minute holds and independent seeds required for promotion.

## Mathematical scope

For count c>0, byte sum b, next size s, enabled budget L: a non-flushed prefix satisfies b+s <= L. A first item exceeding L is sent alone. Flush partitions the original ordered list; concatenating those partitions yields exactly the original list. Kernel failures follow existing per-batch accounting and reliable retransmission. For port jobs with costs w_i and m workers, max(sum(w_i)/m,max(w_i)) is a lower bound, not a guarantee that historical weights achieve it. Real elapsed costs include kernel and scheduling variability. No global optimality or speedup is claimed.

## Pending

No terrain/spawn redesign, new kernel mechanism, or removal of protocol-required work was performed. Inspect measured worker/service breakdown before larger refactors. Validate the Lean additions and Rust checks locally; neither was run by the editing agent.
