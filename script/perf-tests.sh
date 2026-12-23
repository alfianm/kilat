#!/usr/bin/env bash
# Test performa dengan optimasi release (tanpa LTO supaya build cepat):
# - kilat-syntax: parse + highlight 10.000 baris < 100 ms
# - kilat-editor: scroll 10.000 baris tanpa frame > 16 ms (window headless,
#   text system CoreText asli)
# - kilat-app: ketik di file yang sama tanpa frame window penuh > 16 ms
# Hasil dicatat ke docs/BASELINE_SCROLL.md.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target/perf}"

TMP="$(mktemp -d -t kilat-perf)"
trap 'rm -rf "$TMP"' EXIT

cargo test --release -p kilat-syntax --test perf -- --nocapture | tee "$TMP/syntax.log"
cargo test --release -p kilat-editor --test scroll_frame | tee "$TMP/scroll.log"
cargo test --release -p kilat-app typing_frame_time -- --ignored --nocapture | tee "$TMP/window.log"

HIGHLIGHT="$(sed -nE 's/.*parse \+ highlight 10.000 baris: (.*)/\1/p' "$TMP/syntax.log" | head -1)"
SCROLL="$(sed -nE 's/^scroll 10.000 baris: (.*)/\1/p' "$TMP/scroll.log" | head -1)"
VIEW="$(sed -nE 's/^window (.*) per frame/\1/p' "$TMP/scroll.log" | head -1)"
OPEN="$(sed -nE 's/^buka \+ highlight penuh 10.000 baris: (.*)/\1/p' "$TMP/scroll.log" | head -1)"
TYPING="$(sed -nE 's/^ketik 1 karakter \(input \+ frame\): (.*)/\1/p' "$TMP/scroll.log" | head -1)"
WINDOW="$(sed -nE 's/^ketik di window penuh: (.*)/\1/p' "$TMP/window.log" | head -1)"

OUT="docs/BASELINE_SCROLL.md"
if [[ ! -f "$OUT" ]]; then
  cat >"$OUT" <<'MD'
# BASELINE: highlight dan scroll file besar

- `perf-tests.sh` (headless): `big.rs` 10.000 baris. Highlight = parse + query penuh
  di kilat-syntax. Scroll = window GPUI headless dengan text system CoreText asli,
  gulir 40 baris per langkah, durasi `Window::draw` (render + layout + paint) per frame.
  Ketik window penuh = satu ketikan + `Window::draw` seluruh window Kilat 1920×1080.
- `scroll-bench.sh` (app sungguhan): `frame duration` dari GPUI (`ZED_MEASUREMENTS=1`);
  butuh layar aktif (macOS tidak memberi frame ke window di balik lock screen).

AC T4: highlight < 100 ms. AC T5 dan T23: tidak ada frame > 16 ms.

| tanggal | commit | sumber | hasil |
| --- | --- | --- | --- |
MD
fi
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo uncommitted)"
if [[ -n "$(git status --porcelain 2>/dev/null)" ]]; then COMMIT="${COMMIT}+dirty"; fi
echo "| $(date '+%Y-%m-%d %H:%M') | $COMMIT | perf-tests (headless) | highlight ${HIGHLIGHT:-n/a}; scroll ${SCROLL:-n/a} (${VIEW:-n/a}); ketik ${TYPING:-n/a}; ketik window penuh ${WINDOW:-n/a}; buka+highlight ${OPEN:-n/a} |" >>"$OUT"
echo "highlight=${HIGHLIGHT:-n/a} scroll=${SCROLL:-n/a} typing=${TYPING:-n/a} window=${WINDOW:-n/a} open=${OPEN:-n/a}"
