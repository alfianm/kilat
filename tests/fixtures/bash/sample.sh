#!/usr/bin/env bash
# Build dan ukur
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COUNT=${1:-3}

for i in $(seq 1 "$COUNT"); do
  if [[ -f "$ROOT/target/release/kilat" ]]; then
    echo "run $i: $ROOT" | tee -a /tmp/log.txt
  else
    cargo build --release 2>/dev/null || exit 1
  fi
done

function cleanup() { rm -rf "${TMP:-/tmp/x}"; }
trap cleanup EXIT
