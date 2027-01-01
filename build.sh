#!/usr/bin/env bash
# Builds the AppImage. Usage: ./build.sh [TARGET FILE]
# Rust and Zig are downloaded to build/, nothing is installed on the system.
set -euo pipefail
P=$(cd "$(dirname "$0")" && pwd); A=$P/build/AppDir; D=$P/build/dl
OUT=$(realpath -m "${1:-$P/Synthorizon-x86_64.AppImage}")
export RUSTUP_HOME=$P/build/rustup CARGO_HOME=$P/build/cargo CARGO_TARGET_DIR=$P/build/target
export PATH=$CARGO_HOME/bin:$PATH
mkdir -p "$D"

fetch() { # name, URL, SHA-256
    [ -f "$D/$1" ] || curl -fL -o "$D/$1" "$2"
    echo "$3  $D/$1" | sha256sum -c --quiet
}
PYPI=https://files.pythonhosted.org/packages
fetch ziglang.whl $PYPI/59/e3/2a34676370a11c36b7cd04ffb2439c1089c0530cf4b01408c77cf7f8d9c3/ziglang-0.17.1-py3-none-manylinux_2_12_x86_64.manylinux2010_x86_64.musllinux_1_1_x86_64.whl \
    ea6cc5d87b033cf0aedfbc8f9549a908cae6c50ac31f1698188fa48a74524b54
fetch appimagetool-1.9.1 https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch runtime-20251108 https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
chmod +x "$D/appimagetool-1.9.1"
if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
    fetch rustup-init https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-unknown-linux-gnu/rustup-init \
        dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
    chmod +x "$D/rustup-init"
    "$D/rustup-init" -y --no-modify-path --profile minimal -c clippy -c rustfmt
fi
[ -x "$CARGO_HOME/bin/cargo-zigbuild" ] || cargo install --locked cargo-zigbuild@0.25.1
unpack() { python3 -I -m zipfile -e "$1" "$2"; }
[ -d "$P/build/zig" ] || unpack "$D/ziglang.whl" "$P/build/zig"
export CARGO_ZIGBUILD_ZIG_PATH=$P/build/zig/ziglang/zig
chmod +x "$CARGO_ZIGBUILD_ZIG_PATH"

# Link against glibc 2.28 so the program also runs on older systems
export RUSTFLAGS="--remap-path-prefix=$P=. --remap-path-prefix=$CARGO_HOME=cargo"
cd "$P"
cargo zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.28

rm -rf "$A"; mkdir -p "$A/usr/bin" "$A/usr/share/licenses"
cp "$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/synthorizon" "$A/usr/bin/"
chmod 755 "$A/usr/bin/"*
cp LICENSE THIRD_PARTY.md "$A/usr/share/licenses/"
python3 packaging/licenses.py x86_64-unknown-linux-gnu "$A/usr/share/licenses/crates"
cp assets/synthorizon.png "$A/"; ln -s synthorizon.png "$A/.DirIcon"
ln -s usr/bin/synthorizon "$A/AppRun"
cat > "$A/synthorizon.desktop" <<'E'
[Desktop Entry]
Type=Application
Name=Synthorizon
Comment=Retro landscape that dances to your music
Exec=AppRun
Icon=synthorizon
Terminal=false
Categories=AudioVideo;Audio;
StartupWMClass=synthorizon
E
desktop-file-validate "$A/synthorizon.desktop"
ARCH=x86_64 "$D/appimagetool-1.9.1" --no-appstream --runtime-file "$D/runtime-20251108" "$A" "$P/build/new.AppImage"
# Rename instead of overwriting so a running app does not crash
mv -f "$P/build/new.AppImage" "$OUT"
