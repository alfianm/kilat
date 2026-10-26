#!/usr/bin/env bash
# Benchmark scroll: buka file 10.000 baris, gulir otomatis sampai akhir
# (KILAT_SCROLL_BENCH), kumpulkan durasi frame dari GPUI (ZED_MEASUREMENTS=1),
# lalu tambahkan ringkasan ke docs/BASELINE_SCROLL.md.
#
# Pemakaian: script/scroll-bench.sh [--no-build] [file]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

BUILD=1
if [[ "${1:-}" == "--no-build" ]]; then BUILD=0; shift; fi
FILE="${1:-tests/fixtures/sample-project/core/src/big.rs}"
BIN="target/release/kilat"

if [[ "$BUILD" == 1 ]]; then cargo build --release -p kilat-app; fi
[[ -x "$BIN" ]] || { echo "binary tidak ada: $BIN" >&2; exit 1; }

TMP="$(mktemp -d -t kilat-scroll)"
trap 'rm -rf "$TMP"' EXIT

ZED_MEASUREMENTS=1 KILAT_SCROLL_BENCH=1 KILAT_SCROLL_BENCH_QUIT=1 \
  KILAT_LOG_DIR="$TMP" KILAT_CONFIG_DIR="$TMP/config" \
  "$BIN" "$(dirname "$FILE")" "$FILE" 2>"$TMP/stderr.log" &
PID=$!

# Maks 120 detik.
for _ in $(seq 1 1200); do
  kill -0 "$PID" 2>/dev/null || break
  sleep 0.1
done
if kill -0 "$PID" 2>/dev/null; then
  kill "$PID" 2>/dev/null || true
  echo "timeout: scroll bench tidak selesai" >&2
fi
wait "$PID" 2>/dev/null || true

grep -q 'scroll bench selesai' "$TMP/kilat.log" || {
  echo "scroll bench tidak selesai; log:" >&2
  cat "$TMP/kilat.log" >&2
  exit 1
}

# "frame duration: 1.234567ms" / "850.5µs" → milidetik.
python3 - "$TMP/stderr.log" "$TMP/kilat.log" <<'PY' >"$TMP/summary.txt"
import re, sys
durations = []
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    m = re.match(r"frame duration: ([0-9.]+)(ns|µs|us|ms|s)$", line.strip())
    if not m:
        continue
    value, unit = float(m.group(1)), m.group(2)
    scale = {"ns": 1e-6, "µs": 1e-3, "us": 1e-3, "ms": 1.0, "s": 1000.0}[unit]
    durations.append(value * scale)
log = open(sys.argv[2], encoding="utf-8").read()
open_ms = re.search(r"open_ms=(\d+)", log)
if not durations:
    print("frames=0")
    sys.exit(0)
durations.sort()
p = lambda q: durations[min(len(durations) - 1, int(q * len(durations)))]
over = sum(1 for d in durations if d > 16.0)
print(f"frames={len(durations)} max_ms={durations[-1]:.2f} p99_ms={p(0.99):.2f} "
      f"p50_ms={p(0.5):.2f} over16={over} open_ms={open_ms.group(1) if open_ms else 'n/a'}")
PY
SUMMARY="$(cat "$TMP/summary.txt")"

OUT="docs/BASELINE_SCROLL.md"
[[ -f "$OUT" ]] || { echo "jalankan script/perf-tests.sh dulu untuk membuat $OUT" >&2; }
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo uncommitted)"
if [[ -n "$(git status --porcelain 2>/dev/null)" ]]; then COMMIT="${COMMIT}+dirty"; fi
echo "| $(date '+%Y-%m-%d %H:%M') | $COMMIT | scroll-bench (app) $(basename "$FILE") | $SUMMARY |" >>"$OUT"
echo "$SUMMARY"
