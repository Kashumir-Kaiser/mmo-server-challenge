# Threshold candidate — local and two-machine referee reproduction

Status: aggressive unbenchmarked candidate. The official 9,000-player hold passed, the 10,000-player hold failed (p99 978 ms). Target is a valid sustained 16k–20k, not a short ramp or server-work metric. This profile does not change gameplay, exact visibility radii, tick cadence, terrain, the core contract or bot treatment.

## Deployment

config/threshold.env is the single source of truth. run.sh applies it by default (4 fan workers, 2 grouped receive threads handling all 16 ports, 2 bounded asynchronous senders). Explicit environment variables override it; TIDE_PROFILE=reference selects the original launch behavior. On smaller or non-BMI2 hosts run.sh adjusts the default fan count / affinity / membership for portability. The local benchmark runner launches the binary directly, so select --profiles threshold to apply the same candidate and thread counts; pass explicit overrides for smaller hosts.

All three major phases are enabled: tile AOI with partial bulk and common-prefix alignment, framed shared STATE with scatter/copy fallback, spatial-owned fanout with deferred ring completion, round wait and topology-aware physical layout. Enable supporting grid reuse, word-runs, grouped RX, split reliable ownership, pooled allocations, bounded SPSC queues and existing packet/descriptor optimizations.

Do not enable every mutually exclusive or unmeasured experiment simultaneously. Symmetric geometry is OFF initially: its serial matrix construction and transpose may worsen the tick cliff. AVX auto uses AVX2 when available; benchmark AVX-512 separately because of frequency effects. GRO, busy polling, nonessential feature builds, allocator changes, and alternative geometry caches remain control values. The official machine's exposed SMT topology is checked at startup; use TIDE_PIN_LAYOUT=off if unavailable. The selected thread allocation is an engineering hypothesis, not a measured winner.

## Local screen

From the repository root, on Linux or WSL2 with a current Rust toolchain and sufficient FD limit:

~~~sh
git switch optimization
git pull --ff-only origin optimization
entry=submissions/million-pound-fish-Kashumir-Kaiser
cargo build --release --locked -p tide-bot
cargo build --release --locked --manifest-path "$entry/Cargo.toml" -p tide-server
cargo test --release --locked --manifest-path "$entry/Cargo.toml" -p tide-server --bins
ulimit -n 1000000  # subject to the host's hard limit; check ulimit -Hn
python3 "$entry/tools/bench.py" --mode ramp --ramp-start 8000 --count 20000 \
  --step-secs 45 --judgment-window 25 --seeds 739538577 \
  --profiles threshold --workers 4 --senders 2 --bot-threads 4 \
  --setting TIDE_PIN_LAYOUT=off
~~~

For a smaller shared machine, decrease workers/senders and bot count, and if BMI2 is missing use --setting TIDE_MEMBERSHIP=mask. Local loopback measurements are not official scores. Separate server and bot CPUs if the host has enough cores. The runner writes server.log, referee.json, config.json and summary artifacts; treat void load-generator reports as inconclusive. The runner deliberately uses --half 0 for local screening. To run a fresh full hold:

~~~sh
python3 "$entry/tools/bench.py" --mode hold --count 16000 --secs 300 \
  --warmup ramp --step-secs 60 --seeds 739538577 --profiles threshold \
  --workers 4 --senders 2 --bot-threads 4 --setting TIDE_PIN_LAYOUT=off
~~~

Use --profiles threshold threshold-copy threshold-no-shared, or isolated variants threshold-no-tile, threshold-symmetric, threshold-avx512, threshold-unpinned, threshold-no-overlap and threshold-control. Keep the same seeds, bots, server resources and thread counts. The threshold-control is a matched-thread control, not the historical official binary. Use a separate worktree at the actual official commit and its original run configuration for a historical comparison.

## Closest reproduction: two user-controlled AWS instances

The official ops/bench/drive.sh runs the unmodified base-branch tide-bot on a c6in.8xlarge load generator against a c6in.2xlarge game server, Ubuntu 24.04, over private networking. No official GitHub run is needed for a private reproduction. Use two instances in the same VPC/AZ; permit UDP 7000–7015 from only the load generator security group. Use the organizer base revision's unmodified bot and ops/tune-linux.sh. Apply that script as root to both machines and set a sufficiently large NOFILE limit (official 1,000,000). Build the submission server on the server, from the submission workspace, and the base bot on the load generator, from the repository root. Copy the exact candidate terrain.txt to the load generator. Same seeds on every fresh stage. Example:

Server, in submission directory:
~~~sh
HOTSPOT_SEED=739538577 PORT=7000 ./run.sh
~~~

Load generator, from the base repository (set SERVER_IP to the server private address):
~~~sh
BOT=./target/release/tide-bot
SEED=739538577
BOT_SEED=123456789
"$BOT" --host "$SERVER_IP" --port 7000 --seed "$SEED" --bot-seed "$BOT_SEED" \
  --terrain ./terrain.txt --mode check --count 200 --secs 120 --out check.json
# Stop and restart the server fresh with the same seed before each command.
"$BOT" --host "$SERVER_IP" --port 7000 --seed "$SEED" --bot-seed "$BOT_SEED" \
  --terrain ./terrain.txt --mode ramp --start 1000 --step 1000 --step-secs 60 \
  --window 45 --half 500 --max 20000 --out ramp.json
# Replace 16000 with the highest passing ramp count, restart server.
"$BOT" --host "$SERVER_IP" --port 7000 --seed "$SEED" --bot-seed "$BOT_SEED" \
  --terrain ./terrain.txt --mode hold --count 16000 --secs 300 --out hold16000.json
~~~

If the hold fails validly, step down 1,000 with fresh server each time. If the referee says void, rerun / scale load generator; do not count a void as a server failure or pass. Repeat promising holds with a fresh seed. These are unofficial measurements even with identical instance types; official score is recorded only by competition maintainers. Terminate paid instances when done.

## Validation and limitations

No Rust build, conformance, or capacity measurement was executed in the editing environment. All profile flags are present in the existing runtime registry; actual combined behavior must be tested before official submission. Review full referee report, server stage p99, TX drops, CPU occupancy, actual NIC allowance counters and sustained bytes/sec. A local server's fanout p99 alone is not a valid score; deferred TX can shift work between ticks. No predicted or guaranteed 16k result.


## Startup correction and conformance shortcut

The initial combined profile incorrectly used TIDE_REL_EVENT_MOVE=on. The Rust mode selector accepts off, single or shared; the corrected value is shared. This is a runtime configuration correction, so an already compiled candidate can run with it without recompilation. The local runner now validates selected enum modes and prints the last 40 server-log lines on startup failure (or positive server exit), and supports the organizer's unscored check mode directly:

~~~sh
python3 "$entry/tools/bench.py" --mode check --count 200 --secs 120 \
  --seeds 739538577 --profiles threshold --workers 4 --senders 2 \
  --bot-threads 4 --setting TIDE_PIN_LAYOUT=off
~~~

Check uses the unmodified referee's exit status, not a capacity score (the referee intentionally does not produce a scored JSON report for check). If startup still fails, use the displayed server log to diagnose the next issue; a WSL host lacking BMI2 can additionally set TIDE_MEMBERSHIP=mask. The one Rust Range::is_empty qualification removes a future-incompatibility warning on the next build; it does not affect startup.
