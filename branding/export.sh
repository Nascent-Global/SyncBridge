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

# The Linux tray wants raw pixels: 48x48, four bytes each (alpha, red, green, blue).
python3 - "$out/linux/48.png" "$out/tray-linux.argb" <<'PY'
import struct, sys, zlib
data = open(sys.argv[1], 'rb').read()
at, packed = 8, b''
while at < len(data):
    length, kind = struct.unpack('>I4s', data[at:at + 8])
    if kind == b'IDAT':
        packed += data[at + 8:at + 8 + length]
    at += length + 12
raw, line, pixels = zlib.decompress(packed), bytearray(48 * 4), bytearray()
for y in range(48):
    start = y * (48 * 4 + 1)
    kind, row = raw[start], bytearray(raw[start + 1:start + 1 + 48 * 4])
    for i in range(48 * 4):
        a = row[i - 4] if i >= 4 else 0
        b, c = line[i], line[i - 4] if i >= 4 else 0
        p = a + b - c
        near = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
        row[i] = (row[i] + (0, a, b, (a + b) // 2, near)[kind]) & 255
    line = row
    for r, g, b, a in zip(*[iter(row)] * 4):
        pixels += bytes((a, r, g, b))
open(sys.argv[2], 'wb').write(pixels)
PY
