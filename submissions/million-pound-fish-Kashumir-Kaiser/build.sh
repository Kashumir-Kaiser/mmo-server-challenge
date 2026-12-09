#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked -p tide-server
cp terrain.txt web/terrain.txt
