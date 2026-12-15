#!/usr/bin/env bash
# Build the Windows installer (.msi) and portable zip on Linux (Ubuntu 24.04), for when GitHub
# Actions is off. Everything comes from the Ubuntu and crates.io registries:
#   apt-get install -y mingw-w64 wixl msitools zip rustc-1.97 cargo-1.97 rust-1.97-src
# Ubuntu ships no Windows standard library, so it is built here from rust-1.97-src (-Z build-std).
# Ubuntu's copy of that source drops std's `windows-link` dependency: put it back first with
#   [target.'cfg(windows)'.dependencies.windows-link]
#   path = "../windows_link"
# and `windows_raw_dylib = ["windows-link/windows_raw_dylib"]` in library/std/Cargo.toml.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
label=${CADCRAFT_VERSION:-$version-it}
target=x86_64-pc-windows-gnu
out=${DIST:-$root/dist/release}
export RUSTC_BOOTSTRAP=1 RUSTC=${RUSTC:-/usr/bin/rustc-1.97} CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target}
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C target-feature=+crt-static"
export CADCRAFT_REQUIRE_WINRES=1
CADCRAFT_BUILD_SHA=${CADCRAFT_BUILD_SHA:-$(git rev-parse HEAD)}
CADCRAFT_BUILD_DATE=${CADCRAFT_BUILD_DATE:-$(date -u +%F)}
export CADCRAFT_BUILD_SHA CADCRAFT_BUILD_DATE
"${CARGO:-cargo-1.97}" build -Z build-std=std,panic_unwind --release --locked -p cadcraft -p cadcraft-cli --target $target
mkdir -p "$out"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
name=cadcraft-$label-windows-x64
dir=$stage/$name-portable
mkdir "$dir"
for f in cadcraft cadcraft-cli; do
  x86_64-w64-mingw32-strip -o "$dir/$f.exe" "$CARGO_TARGET_DIR/$target/release/$f.exe"
done
wixl -a x64 -D Version="$version" -D BinDir="$dir" -D IconPath="$root/assets/app-icon/cadcraft.ico" \
  -o "$out/$name.msi" packaging/windows/cadcraft-wixl.wxs
cp README.md LICENSE* "$dir"/
(cd "$stage" && rm -f "$out/$name-portable.zip" && zip -qr "$out/$name-portable.zip" "$name-portable")
ls -l "$out"
