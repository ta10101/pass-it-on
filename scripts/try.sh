#!/usr/bin/env bash
# Build the app and open two copies on this computer, so you can play both people.
# Run inside the Holochain dev shell (see the README).
set -euo pipefail; cd "$(dirname "$0")/.."
npm ci --no-fund --no-audit
bash scripts/build.sh
npm run build -w ui
(cd src-tauri && cargo build --features tauri/custom-protocol)

# Test builds only talk to a small server on this computer, which introduces the copies to each other.
export INTERNAL_IP=127.0.0.1 BOOTSTRAP_PORT=${BOOTSTRAP_PORT:-18888}
DATA=${DATA:-$PWD/try-data}
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
kitsune2-bootstrap-srv --listen "127.0.0.1:$BOOTSTRAP_PORT" >/dev/null 2>&1 &
sleep 1
for person in one two; do
  mkdir -p "$DATA/$person"
  PIO_DATA_DIR="$DATA/$person/holochain" XDG_DATA_HOME="$DATA/$person/data" XDG_CACHE_HOME="$DATA/$person/cache" \
    src-tauri/target/debug/pass-it-on &
  apps+=($!)
done
echo "Two copies are open. Close both windows, or press Ctrl+C here, to stop."
wait "${apps[@]}"
