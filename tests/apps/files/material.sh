# A folder with a bit of everything: photos, 3000 files, odd names, one without permission, a password-protected archive… → $1
cd "$1"; mkdir -p Fotos muchos mezcla/"sub carpeta"/otra vacia
python3 - <<'PY'
import struct, zlib, math
def png(path, w, h, color):
    rows = bytearray()
    for y in range(h):
        rows.append(0)
        for x in range(w):
            dentro = (x - w / 3) ** 2 + (y - h / 2) ** 2 < (h / 3) ** 2
            rows += bytes((240, 230, 220) if dentro else [min(255, c * (h + y) // (2 * h)) for c in color])
    def chunk(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(rows), 1)) + chunk(b"IEND", b""))
for i in range(12):
    png(f"Fotos/foto {i:02d}.png", 200 + 20 * i, 150 + 10 * (i % 7), ((i * 67 + 90) % 256, (i * 91 + 60) % 256, (i * 53 + 120) % 256))
kinds = "png jpg mp4 mp3 pdf docx txt py qml zip 7z desktop bin xyz".split()
import os
for i in range(3000): open(f"muchos/archivo_{i:04d}.{kinds[i % len(kinds)]}", "wb").close()
for d in range(40): os.mkdir(f"muchos/carpeta {d:02d}")
for n in ["a b c.txt", "canción ñandú.mp3", "#hash.txt", "100% real.pdf", "-x empieza con guion.txt", "--help", ".hidden", "nombre " + "muy " * 30 + "largo.docx",
          "sin_extension", "doble.tar.gz", "emoji 🎮.txt", "comilla's \"doble\".txt", "espacio final .txt", "script.sh", "LEEME", "x" * 200 + ".txt"]:
    open(os.path.join("mezcla", n), "w").write("hola\n")
PY
echo x >mezcla/"sub carpeta"/otra/dentro.txt
ln -s "sub carpeta" mezcla/"enlace a carpeta"; ln -s not-found mezcla/"enlace roto"
cp "Fotos/foto 01.png" mezcla/
echo secreto >s.txt; 7z a -pclave -mhe=on mezcla/protegido.7z s.txt >/dev/null; rm s.txt
(cd mezcla && bsdtar -a -cf bueno.zip "a b c.txt" "sub carpeta")
