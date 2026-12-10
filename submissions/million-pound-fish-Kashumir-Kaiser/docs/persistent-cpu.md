# Phase 3 — Persistent spatial workers and bounded sender overlap

Official target: AWS c6in.2xlarge, eight vCPU and 16 GB RAM, 20 Hz, 9k verified sustained; target 16k–20k. Do not extrapolate speedups from implementation or from a brief ramp.

## Persistent spatial ownership

TIDE_FANOUT=spatial-owned, alternative to affine-balanced (stable slot tiles), spatial (sort mutable references each tick), and rayon (default). One persistent Morton-ordered slot schedule is owned by the simulation thread. Scan authoritative cells to detect changes; stable two-pass 9-bit radix rebuilds only if a live slot joins, leaves, or changes cell. The 400x400 base grid fits the 18-bit Morton key. Buffers are retained. Each worker has an exclusive contiguous range with cuts keyed by (Morton cell, slot), not a temporary Rayon work-stealing task. Cuts are reused across changes and checked every TIDE_FAN_SPATIAL_REBALANCE=4/8(default)/16/32 ticks using smoothed per-view candidate and emitted-byte work hints. Rebalance when predicted maximum exceeds ideal by 25% and the new maximum improves at least 12.5%. Dense cells can split by slot to avoid assigning a whole crowd to one worker. A single expensive viewer remains indivisible. Exactly one visit per live slot; no worker owns a separate world or visibility subset.

Rayon broadcast uses the actual persistent worker index. The existing exclusive-view wrapper visits each slot once, all borrows end on join. Each worker flushes its own TLS UDP queues/cache without a second all-worker broadcast. Nearby viewers share a worker's grid working set and Phase 2 frame cache; this is a locality optimization, not an assumption of identical visibility.

## Bounded simulation / TX overlap

TIDE_TX_TICK_BARRIER=end (default) or pre-fanout. Only activates when async SPSC ring senders actually exist (TIDE_TX_RING>0 and --senders>0). The end control waits for every ring's completion after all producer flushes. The candidate instead permits tick N transmission to continue during the sleep, input, simulation, and immutable grid preparation for N+1. Immediately before the first N+1 fan-out publication, wait for all N completions. No N+1 packets can overtake N due to producer migration, and only one tick may be in flight. The ring capacity and normal full-ring backpressure remain intact. The final run-loop exit drains deferred work. All transmitted bytes, raw snapshots and framed bodies are owned by their queued plans. This never permits reading live mutable grid rows on a sender.

A previous tick's network completion can now fall outside that tick's server-work measurement. Compare referee end-to-end p99, delivery/drop and hold stability, not just the server fanout p99. The deferred barrier is included in the next fanout measurement. CPU contention can negate any overlap benefit.

## A/B

Use tools/bench.py named profiles:
- fanout-affine-balanced-indexed versus fanout-spatial-owned (then 4/16/32 interval variants).
- tx-ring-overlap-control versus tx-ring-overlap with the same nonzero --senders, ring capacity and all other settings.
- fanout-spatial-owned-overlap only after isolated measurements.
- Combine with tile-common-copy or tile-common-scatter using explicit --setting values after isolated holds.

Physical-core placement and further fused kernels are separate follow-ups. No assumed CPU numbering or SMT mapping. Record actual lscpu -e=CPU,CORE,SOCKET,NODE and inherited mask before testing. Keep real server thread count, bot placement, transport and network constraints identical across candidates.

Correctness: cargo test --release --locked --manifest-path submissions/million-pound-fish-Kashumir-Kaiser/Cargo.toml -p tide-server spatial_owned

Added stable radix, unchanged schedule reuse, per-slot uniqueness and worker ownership tests. Native compile and official benchmark not executed here.
