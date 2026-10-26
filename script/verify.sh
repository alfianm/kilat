#!/usr/bin/env bash
# Jalankan semua verifikasi wajib (sama dengan CI). Berhenti di langkah pertama yang gagal.
set -uo pipefail
cd "$(dirname "$0")/.."

run() {
  echo "==> $*"
  "$@"
  local code=$?
  if [[ $code -ne 0 ]]; then
    echo "GAGAL (exit $code): $*"
    exit "$code"
  fi
}

run cargo fmt --all -- --check
run cargo clippy --workspace --all-targets -- -D warnings
run cargo test --workspace
if [[ "${SKIP_RELEASE:-0}" != 1 ]]; then
  run cargo build --release -p kilat-app
fi
echo "VERIFY OK"
