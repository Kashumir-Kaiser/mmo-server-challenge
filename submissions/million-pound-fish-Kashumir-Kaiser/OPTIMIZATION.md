# Optimization branch — phase 1

Baseline: `d961e46` (gameplay and optimization start here). All changes stay
inside this submission. Keep the protocol, 20 Hz tick, layer-independent AOI,
50/150/155-unit radii and four stable subject phases unchanged.

## This change

- Stage timers: input, simulation, grid, fan-out (including inline sends and
  worker flush), IO wake, total work and start lateness. Every 100 ticks report
  work p95/p99, stage p99 and count of work exceeding 50 ms. Logging itself,
  async sends and client arrival jitter are not included in work time.
- Grid rebuild keeps the existing comparison sort and wire ordering, then
  produces contiguous coordinate and identity arrays. No per-viewer copies.
- The 16-lane scalar reference kernel produces inclusive outer/entry masks,
  with explicit multiply then add. Tail lanes are never read.
- Membership uses permanent-ID bitsets (8 KiB maximum dense storage per viewer,
  lazily grown) plus a sparse set for IDs >= 65536. Per-phase ID lists support
  due-phase departure detection and are reused. Never key identity by a recycled
  player slot. Due-phase accepted IDs are temporarily unmarked; old IDs still
  marked at the end leave, then the accepted IDs are restored. Near visits of
  non-due phases are additive; their departure waits until their due phase.
- Existing encode-once 13-byte records, reliable INFO/LEAVE, and GSO remain.

## Verification and measurement

From this submission directory:

    cargo test --release --locked
    node tools/check-parity.mjs
    node tools/check-art.mjs
    ./build.sh

Run the official bot check and the 300 s hold as described in README.md and
the repository core contract. Compare against the baseline commit on the same
hardware, same seed, same bot workload, same flags. Repeat with fresh servers
and several seeds. Record total work p95/p99, fan-out p99, grid p99, jitter,
latency, visibility, bandwidth, drops, CPU and memory. Never infer capacity
from microbenchmarks alone. Use perf stat/record on Linux when available.
This commit contains regression tests but has not been benchmarked.

## Next steps (gated by measurements)

1. Compare scalar SoA vs baseline; benchmark radix or incremental grid indexing.
2. Batch incoming Linux UDP datagrams; preserve scalar fallback and limits.
3. Freeze core rules in Lean, prove integer/membership/packet invariants and
   define a verified or differentially tested emitter. No proof claims yet.
4. Add AVX2/AVX-512 kernels with runtime feature dispatch, exact arithmetic and
   scalar parity. Benchmark both on the scoring box.
5. Tune thread ownership and syscalls; only use assembly where justified.
