#!/usr/bin/env bash
# Ukur startup, RAM idle, dan ukuran binary Kilat; tambahkan hasilnya ke docs/BASELINE.md.
#
# Pemakaian:
#   script/measure.sh [--no-build] [--note "teks"] [folder] [file...]
# Default folder: tests/fixtures/sample-project. File tambahan dibuka sebagai tab
# (dipakai untuk metrik "1 project terbuka, 3 tab").
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

BUILD=1
NOTE=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-build) BUILD=0; shift ;;
    --note) NOTE="$2"; shift 2 ;;
    *) break ;;
  esac
done

FOLDER="${1:-tests/fixtures/sample-project}"
shift || true
FILES=("$@")
IDLE_SECS="${KILAT_MEASURE_IDLE_SECS:-3}"
BIN="target/release/kilat"

if [[ ! -d "$FOLDER" ]]; then
  echo "folder tidak ada: $FOLDER" >&2
  exit 1
fi

if [[ "$BUILD" == 1 ]]; then
  cargo build --release -p kilat-app
fi
[[ -x "$BIN" ]] || { echo "binary tidak ada: $BIN" >&2; exit 1; }

LOG_DIR="$(mktemp -d -t kilat-measure)"
trap 'rm -rf "$LOG_DIR"' EXIT
RUNS="${KILAT_MEASURE_RUNS:-3}"

now_ms() { python3 -c 'import time; print(int(time.time() * 1000))'; }
median() { sort -n | awk '{ v[NR] = $1 } END { if (NR == 0) print "n/a"; else print v[int((NR + 1) / 2)] }'; }

STARTUPS=()
WALLS=()
for run in $(seq 1 "$RUNS"); do
  RUN_DIR="$LOG_DIR/run$run"
  mkdir -p "$RUN_DIR"
  LAUNCH_MS="$(now_ms)"
  KILAT_LOG_DIR="$RUN_DIR" KILAT_CONFIG_DIR="${KILAT_CONFIG_DIR:-$LOG_DIR/config}" \
    "$BIN" "$FOLDER" ${FILES[@]+"${FILES[@]}"} &
  PID=$!

  # Tunggu frame pertama (maks 30 detik).
  for _ in $(seq 1 300); do
    grep -q 'startup_ms=' "$RUN_DIR/kilat.log" 2>/dev/null && break
    kill -0 "$PID" 2>/dev/null || break
    sleep 0.1
  done

  LOG_LINE="$(grep -m1 'startup_ms=' "$RUN_DIR/kilat.log" || true)"
  STARTUP="$(sed -nE 's/.*startup_ms=([0-9]+).*/\1/p' <<<"$LOG_LINE")"
  READY="$(sed -nE 's/.*ready_epoch_ms=([0-9]+).*/\1/p' <<<"$LOG_LINE")"
  [[ -n "$STARTUP" ]] && STARTUPS+=("$STARTUP")
  [[ -n "$READY" ]] && WALLS+=("$((READY - LAUNCH_MS))")

  if [[ "$run" -lt "$RUNS" ]]; then
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
  fi
done

# Run terakhir dibiarkan idle sebelum RAM diukur.
sleep "$IDLE_SECS"
if ! kill -0 "$PID" 2>/dev/null; then
  echo "kilat berhenti sebelum diukur; log:" >&2
  cat "$RUN_DIR/kilat.log" >&2 || true
  exit 1
fi

RSS_KB="$(ps -o rss= -p "$PID" | tr -d ' ')"
RSS_MB="$(awk -v kb="$RSS_KB" 'BEGIN { printf "%.1f", kb / 1024 }')"
# phys_footprint = kolom "Memory" di Activity Monitor.
FOOTPRINT_MB="$(footprint -p "$PID" 2>/dev/null \
  | awk '/phys_footprint:/ { v=$2; u=$3; if (u=="KB") v/=1024; if (u=="GB") v*=1024; printf "%.1f", v; exit }')"
FOOTPRINT_MB="${FOOTPRINT_MB:-n/a}"

kill "$PID" 2>/dev/null || true
wait "$PID" 2>/dev/null || true

STARTUP_MS="$(printf '%s\n' ${STARTUPS[@]+"${STARTUPS[@]}"} | median)"
WALL_MS="$(printf '%s\n' ${WALLS[@]+"${WALLS[@]}"} | median)"
FIRST_MS="${STARTUPS[0]:-n/a}"

size_mb() { du -sk "$1" | awk '{ printf "%.1f", $1 / 1024 }'; }
BINARY_MB="$(size_mb "$BIN")"
APP_MB="n/a"
for app in target/release/bundle/macos/Kilat.app dist/Kilat.app; do
  if [[ -d "$app" ]]; then APP_MB="$(size_mb "$app")"; break; fi
done

DATE="$(date '+%Y-%m-%d %H:%M')"
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo uncommitted)"
if [[ -n "$(git status --porcelain 2>/dev/null)" ]]; then COMMIT="${COMMIT}+dirty"; fi
TABS="${#FILES[@]}"

BASELINE="docs/BASELINE.md"
if [[ ! -f "$BASELINE" ]]; then
  cat >"$BASELINE" <<'EOF'
# BASELINE: pengukuran performa Kilat

Ditulis otomatis oleh `script/measure.sh` (release build, macOS arm64).

- `startup_ms`: median dari N run (default 3): `main()` sampai callback frame pertama (log internal).
- `first_ms`: run pertama (cache paling dingin).
- `wall_ms`: dari proses diluncurkan oleh script sampai frame pertama (termasuk exec + dyld).
- `rss_mb`: `ps -o rss=` setelah idle beberapa detik (Real Memory).
- `footprint_mb`: `footprint -p` phys_footprint (kolom Memory di Activity Monitor).
- `binary_mb` / `app_mb`: ukuran `target/release/kilat` dan `Kilat.app`.

| tanggal | commit | startup_ms | first_ms | wall_ms | rss_mb | footprint_mb | binary_mb | app_mb | tab | catatan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
EOF
fi
echo "| $DATE | $COMMIT | $STARTUP_MS | $FIRST_MS | $WALL_MS | $RSS_MB | $FOOTPRINT_MB | $BINARY_MB | $APP_MB | $TABS | $NOTE |" >>"$BASELINE"

echo "startup_ms=$STARTUP_MS first_ms=$FIRST_MS wall_ms=$WALL_MS rss_mb=$RSS_MB footprint_mb=$FOOTPRINT_MB binary_mb=$BINARY_MB app_mb=$APP_MB tabs=$TABS"
