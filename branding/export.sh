#!/bin/sh
# Regenerates the desktop icons from icon.svg.
# Needs rsvg-convert (brew install librsvg) and, for the .icns, macOS iconutil.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out="$here/../rust/crates/desktop/assets"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$out/linux" "$tmp/SyncBridge.iconset"

for s in 16 24 32 48 64 128 256 512; do
  rsvg-convert -w $s -h $s "$here/icon.svg" -o "$out/linux/$s.png"
done

# macOS icons sit on an 824px tile inside a 1024px canvas.
sed 's/viewBox="0 0 100 100"/viewBox="-12.136 -12.136 124.272 124.272"/' \
  "$here/icon.svg" > "$tmp/mac.svg"
for s in 16 32 64 128 256 512 1024; do
  rsvg-convert -w $s -h $s "$tmp/mac.svg" -o "$tmp/$s.png"
done
for s in 16 32 128 256 512; do
  cp "$tmp/$s.png" "$tmp/SyncBridge.iconset/icon_${s}x${s}.png"
  cp "$tmp/$((s * 2)).png" "$tmp/SyncBridge.iconset/icon_${s}x${s}@2x.png"
done
iconutil -c icns "$tmp/SyncBridge.iconset" -o "$out/syncbridge.icns"
