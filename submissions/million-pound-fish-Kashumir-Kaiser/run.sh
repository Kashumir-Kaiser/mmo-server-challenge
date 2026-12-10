#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Best recorded passing local screen; preserve the optimized default kernels.
export TIDE_UDP_IO=4
exec ./target/release/tide-server --port "${PORT:-7000}" --terrain terrain.txt --workers 2 --senders 1
