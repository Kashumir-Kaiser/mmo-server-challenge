#!/bin/sh
# Developer acceptance suite; not invoked by the scored server's run path.
set -eu
cd "$(dirname "$0")/.."
node -e 'if(Number(process.versions.node.split(".")[0])<22)throw Error("Node.js 22+ required")'
for test in tools/check-*.mjs; do
    printf '\n--- %s ---\n' "$test"
    node "$test"
done
cargo test --release --locked
cargo test --release --locked -p tide-server --features devtools
if [ "${1:-}" ]; then
    python3 tools/bridge_smoke.py "$1"
fi
