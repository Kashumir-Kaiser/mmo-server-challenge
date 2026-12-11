# Build-time research (optimization branch only)

No new branch, official build change, or referee modification is required.
All commands below are **owner-run**. Nothing is measured or validated merely
by generating these scripts.

Run from `submissions/million-pound-fish-Kashumir-Kaiser`. Use the unmodified
upstream tide-bot binary (the default path is the repository root target).
Specify the same `--features`, `--terrain`, worker/sender counts, CPU lists,
role pins, bot threads and `--setting KEY=VALUE` for each paired experiment.

## Compiler pair

```sh
python3 tools/build_matrix.py --variants generic-fat native-fat native-thin \
  --profile threshold --run --count 10000 --secs 300 --seeds 84 9182 \
  --out results/compiler-hotspot
```

Binaries: results/compiler-hotspot/bin/<variant>/tide-server.
manifest.json records flags, features, host CPU, SHA-256, sizes and wall time.
New target directories do not guarantee cold OS/dependency/compiler caches.
The generic-fat binary is the same-source compiler control. Keep any older
branch-tip binary separately if comparing source changes.

## LLVM PGO

```sh
rustup component add llvm-tools-preview
python3 tools/pgo.py --target-cpu native --lto fat --runtime-profile threshold \
  --mix smoke --skip-eval --out results/pgo-smoke
python3 tools/pgo.py --target-cpu native --lto fat --runtime-profile threshold \
  --mix hotspot --train-seeds 42 617 2027 --eval-count 10000 --eval-secs 300 \
  --eval-seeds 84 9182 --out results/pgo-hotspot
```

The smoke requests 500 bots for 60 seconds. The hotspot mix requests sparse
500/60s instant, dense 4000/130s instant, and redistribution 6000/190s
ramped; weights 1,2,2 respectively. These are planning defaults, not capacity
estimates; all use the ordinary upstream bot. A dense run must demonstrate
sampled records per viewer, UDP pack/sender work and observed hotspot periods.
Override scenes explicitly, e.g.:
```sh
python3 tools/pgo.py --target-cpu native --runtime-profile threshold \
  --train-scene sparse:500:60:instant:1:0:0 \
  --train-scene crowd:2500:150:instant:2:1:32 \
  --train-seeds 42 617 --eval-count 10000 --eval-seeds 84 9182 \
  --out results/pgo-custom
```
Scene format: name:population:seconds:warmup:integer_weight:min_hotspot_periods:min_sampled_records_per_viewer.
The latter two fields are conservative evidence gates, not gameplay settings.
Training counters are enabled by default to document actual sampled work;
this is an explicit exception to matched settings. Set --train-counters 0
for a counters-off smoke or custom scene without dense-record gates.
Evaluation defaults to counters off; use --setting for a deliberate matched
diagnostic evaluation. Training and evaluation seeds must be disjoint.

Each scene/seed receives an isolated raw directory. build-config.json records
the unchanged referee verdict, independent training status, raw hashes, actual
runner configuration hash, logs, observed crowd/jump evidence and sampled
STATE/UDP work. Missing reports, failed shutdowns, generator voids, insufficient
coverage, odds failures and non-timing failures are rejected. Completed
timing-only misses and odds-inconclusive short runs may train; neither is
reported as a capacity pass. If a dense scene is rejected, reduce population
or extend duration and select a new output directory; do not reuse its profiles.
A failed run preserves existing outputs for inspection. Each scene is merged
once, then weighted explicitly in merged.profdata. Keep profdata-show.txt and
build-config.json with the profile. The baseline and optimized executables
remain in separate target directories; their exact paths and hashes are in
the manifest. A/B evaluation preserves the referee exit status.

## Post-link BOLT

After the PGO comparison, start with one layout. The unstripped ELF is built
with relocations; its own instrumented run supplies its own BOLT profile.
```sh
python3 tools/bolt.py --target-cpu native --lto fat --runtime-profile threshold \
  --pgo-profile results/pgo-hotspot/merged.profdata --layouts functions \
  --train-count 2500 --train-secs 150 --min-periods 1 --min-records 32 \
  --train-seeds 42 617 --eval-count 10000 --eval-seeds 84 9182 \
  --out results/bolt-pgo
```
Use matching llvm-bolt, merge-fdata, and readelf. Supply the same compiler
flags and feature set as the PGO build; the PGO profile must correspond to
the source/toolchain/flags. BOLT checks symbol and relocation sections, hashes
the exact linked baseline and its training profile, and compares only with
that baseline. Retain the pre-rewrite executable in baseline/tide-server if
instrumentation or rewriting fails. Use --input with an already linked
relocatable ELF instead if desired. No ordinary submission artifact changes.
