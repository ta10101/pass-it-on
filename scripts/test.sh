#!/usr/bin/env bash
# Build everything, then run both test files at the same time. Run inside the Holochain dev shell.
set -euo pipefail; cd "$(dirname "$0")/.."
bash scripts/build.sh
cargo test --no-run -p journey
export RUST_LOG=${RUST_LOG:-off} CARGO_TERM_QUIET=true
fail=0
timeout 240 cargo test -p journey --test cheating -- --test-threads=4 >/tmp/pio-cheating.log 2>&1 & a=$!
timeout 240 cargo test -p journey --test journeys -- --test-threads=3 >/tmp/pio-journeys.log 2>&1 & b=$!
wait $a || fail=1; wait $b || fail=1
grep -hE "^test |^error|panicked|^assertion|^  (left|right)|expected|^test result" /tmp/pio-cheating.log /tmp/pio-journeys.log | cut -c1-900
exit $fail
