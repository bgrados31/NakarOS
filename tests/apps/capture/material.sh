#!/usr/bin/env bash
set -euo pipefail
dest=$1
mkdir -p "$dest"
# Generates a test PNG image (640x400) with a high-contrast pattern
python3 - "$dest/muestra.png" <<'PY'
import struct, zlib, sys

w, h = 640, 400
rows = []
for y in range(h):
    row = bytearray([0])
    for x in range(w):
        if 80 <= x < 240 and 80 <= y < 180:
            v = 240 if ((x // 4 + y // 4) % 2 == 0) else 20
            row.extend((v, 40, 255 - v, 255))
        elif (x // 40 + y // 40) % 2 == 0:
            row.extend((46, 72, 92, 255))
        else:
            row.extend((30, 48, 64, 255))
    rows.append(bytes(row))

def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xffffffff)

raw = b"".join(rows)
ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b"")
with open(sys.argv[1], "wb") as f:
    f.write(png)
PY
