#!/usr/bin/env bash
# Build the rules and app functions, and pack them. Run inside the Holochain dev shell.
set -euo pipefail; cd "$(dirname "$0")/.."
RUSTFLAGS='--cfg getrandom_backend="custom"' cargo build --release --target wasm32-unknown-unknown --workspace --lib
hc dna pack dnas/pass_it_on/workdir
hc dna pack dnas/pass_it_on/test_workdir
hc app pack workdir
