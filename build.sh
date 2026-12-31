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
[ -f "$D/appimagetool" ] || curl -fL -o "$D/appimagetool" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x "$D/appimagetool"
if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
    curl -fL -o "$D/rustup-init" https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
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

rm -rf "$A"; mkdir -p "$A/usr/bin" "$A/usr/share/licenses/crates"
cp "$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/synthorizon" "$A/usr/bin/"
chmod 755 "$A/usr/bin/"*
cp LICENSE THIRD_PARTY.md "$A/usr/share/licenses/"
# License texts of all linked Rust crates
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu > build/metadata.json
cargo tree --locked -e normal --target x86_64-unknown-linux-gnu --prefix none -f '{p}' > build/crates.txt
python3 -I - "$A/usr/share/licenses/crates" <<'E'
import json, pathlib, shutil, sys
out = pathlib.Path(sys.argv[1])
used = {tuple(l.split()[:2]) for l in open("build/crates.txt") if l.strip()}
index = []
for p in json.load(open("build/metadata.json"))["packages"]:
    if (p["name"], "v" + p["version"]) not in used or p["name"] == "synthorizon":
        continue
    index.append(f'{p["name"]} {p["version"]}: {p["license"] or "see file"} – {p["repository"] or ""}')
    for f in pathlib.Path(p["manifest_path"]).parent.iterdir():
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")):
            d = out / f'{p["name"]}-{p["version"]}'
            d.mkdir(exist_ok=True)
            shutil.copyfile(f, d / f.name)
(out / "INDEX.txt").write_text("\n".join(sorted(index)) + "\n")
E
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
ARCH=x86_64 "$D/appimagetool" --no-appstream "$A" "$P/build/new.AppImage"
# Rename instead of overwriting so a running app does not crash
mv -f "$P/build/new.AppImage" "$OUT"
