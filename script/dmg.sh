#!/usr/bin/env bash
# Bangun installer DMG: Kilat.app + shortcut ke /Applications (seret untuk
# install). Hanya memakai hdiutil bawaan macOS, tanpa unduhan.
# Hasil: target/release/bundle/dmg/Kilat-<versi>-arm64.dmg
#
# Pemakaian: script/dmg.sh [--no-build]   (--no-build: pakai Kilat.app yang ada)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

APP="target/release/bundle/macos/Kilat.app"
if [[ "${1:-}" != "--no-build" ]]; then
  script/bundle.sh
fi
if [[ ! -d "$APP" ]]; then
  echo "error: $APP belum ada (jalankan tanpa --no-build)" >&2
  exit 1
fi

VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' Cargo.toml | head -1)"
OUT="target/release/bundle/dmg/Kilat-${VERSION}-arm64.dmg"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

ditto "$APP" "$STAGE/Kilat.app"
ln -s /Applications "$STAGE/Applications"

mkdir -p "$(dirname "$OUT")"
rm -f "$OUT"
# ULFO (lzfse): lebih kecil dari UDZO, didukung macOS 10.11+.
hdiutil create -volname Kilat -srcfolder "$STAGE" -format ULFO -ov "$OUT" >/dev/null
hdiutil verify -quiet "$OUT"
du -sh "$OUT"
