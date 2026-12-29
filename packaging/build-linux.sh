#!/bin/sh
# Builds and packs Railroads-RE-linux.tar.gz, on next Railroads-RE-Extended-linux.tar.gz.
# Run it on x86_64 Linux with the ALSA development library installed.
set -eu
cd "$(dirname "$0")/.."
. packaging/edition.sh
. packaging/flags.sh
target=${CARGO_TARGET_DIR:-target}
mkdir -p "$target"
target=$(cd "$target" && pwd -P)
add "--remap-path-prefix=$target=target"
export CARGO_ENCODED_RUSTFLAGS="$flags"
triple=x86_64-unknown-linux-gnu
rustup target add "$triple"
cargo build --locked --release -p smr-game --bin smr-game --target "$triple"

pkg="$target/pkg-linux"; archive="$name-linux.tar.gz"
rm -rf "$pkg" "$archive"; mkdir "$pkg"
install -m 755 "$target/$triple/release/smr-game" "$pkg/$name"
cp LICENSE THIRD-PARTY-NOTICES.txt packaging/README.txt "$pkg/"
sh packaging/check-paths.sh "$pkg/$name"

versions=$(LC_ALL=C readelf --version-info "$pkg/$name")
glibc=$(printf '%s\n' "$versions" | sed -nE 's/.*Name: (GLIBC_[0-9]+(\.[0-9]+)+).*/\1/p' | LC_ALL=C sort -V | tail -n 1)
echo "Highest required GLIBC symbol version: ${glibc:-none}"
needed=$(LC_ALL=C readelf -d "$pkg/$name")
echo "Linked shared libraries:"
printf '%s\n' "$needed" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/  \1/p'

tar -czf "$archive" -C "$pkg" "$name" LICENSE THIRD-PARTY-NOTICES.txt README.txt
echo "ready: $PWD/$archive"
