#!/usr/bin/env bash
# Bangun Kilat.app tanpa cargo-packager (fallback): binary release + Info.plist
# + ikon, lalu ad-hoc codesign. Hasil: target/release/bundle/macos/Kilat.app
#
# Pemakaian: script/bundle.sh [--no-build]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "${1:-}" != "--no-build" ]]; then
  cargo build --release -p kilat-app
fi

VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' Cargo.toml | head -1)"
APP="target/release/bundle/macos/Kilat.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/kilat "$APP/Contents/MacOS/kilat"
cp crates/kilat-app/assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"

cat >"$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Kilat</string>
  <key>CFBundleDisplayName</key><string>Kilat</string>
  <key>CFBundleIdentifier</key><string>dev.alfian.kilat</string>
  <key>CFBundleExecutable</key><string>kilat</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
EOF
# CFBundleDocumentTypes (sama dengan info-plist-path cargo-packager).
/usr/libexec/PlistBuddy -c "Merge crates/kilat-app/assets/Info.plist" "$APP/Contents/Info.plist" >/dev/null

codesign --force --sign - "$APP" >/dev/null 2>&1 || echo "peringatan: codesign ad-hoc gagal" >&2
du -sh "$APP"
