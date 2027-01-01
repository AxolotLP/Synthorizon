#!/usr/bin/env bash
# Builds the app for macOS (Apple Silicon). Needs Rust and the Xcode command line tools.
# Usage: ./build-macos.sh [TARGET FILE]
set -euo pipefail
cd "$(dirname "$0")"
OUT=${1:-Synthorizon-macOS-arm64.dmg}
export MACOSX_DEPLOYMENT_TARGET=14.4
T=aarch64-apple-darwin; D=build/macos; A=$D/dmg/Synthorizon.app/Contents
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release --locked --target $T
rm -rf "$D/dmg" "$D/icon.iconset"
mkdir -p "$A/MacOS" "$A/Resources/licenses" "$D/icon.iconset"
cp "${CARGO_TARGET_DIR:-target}/$T/release/synthorizon" "$A/MacOS/"
cp -R LICENSE THIRD_PARTY.md "$A/Resources/licenses/"
python3 packaging/licenses.py $T "$A/Resources/licenses/crates"
for s in 16 32 128 256; do
    sips -z $s $s assets/synthorizon.png --out "$D/icon.iconset/icon_${s}x$s.png" > /dev/null
    sips -z $((s * 2)) $((s * 2)) assets/synthorizon.png --out "$D/icon.iconset/icon_${s}x$s@2x.png" > /dev/null
done
cp assets/synthorizon.png "$D/icon.iconset/icon_512x512.png"
iconutil -c icns -o "$A/Resources/synthorizon.icns" "$D/icon.iconset"
sed "s/@VERSION@/$VERSION/" packaging/Info.plist > "$A/Info.plist"
plutil -lint "$A/Info.plist"
# Without a paid Apple account only a local signature is possible, Apple Silicon requires at least that
codesign --force --sign - "$D/dmg/Synthorizon.app"
codesign --verify --deep --strict "$D/dmg/Synthorizon.app"
ln -s /Applications "$D/dmg/Applications"
rm -f "$OUT"
hdiutil create -volname Synthorizon -srcfolder "$D/dmg" -format UDZO -ov "$OUT"
hdiutil verify "$OUT"
