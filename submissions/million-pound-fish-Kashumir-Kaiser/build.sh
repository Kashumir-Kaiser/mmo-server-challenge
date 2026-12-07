#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked -p tide-server
# The upstream conformance job calls build.sh but does not run submission tests.
# Keep these release regressions in the build gate; no ignored microbenchmarks.
if [ "${TIDE_BUILD_TESTS:-1}" != 0 ]; then
    # Do not invoke rustdoc: the minimal scoring install exports cargo/rustc.
    cargo test --release --locked --workspace --lib --bins
fi
cp terrain.txt web/terrain.txt
