#!/usr/bin/env bash
# Test material for the Store UI (no network, without touching the system).
set -euo pipefail
OUT="$1"
HERE="$(cd "$(dirname "$0")" && pwd)"
SAMPLE="$HERE/../../store/sample-appstream.xml.gz"

mkdir -p "$OUT/icons/128x128" "$OUT/shots" "$OUT/descargas"

# Local sample screenshots (crisp and without depending on internet)
magick -size 960x540 gradient:"#16324f-#2a7f62" -fill white -gravity center -pointsize 42 -annotate +0-20 "Captura de muestra 1" "$OUT/shots/shot1.png"
magick -size 960x540 gradient:"#3b1f47-#ff6b4a" -fill white -gravity center -pointsize 42 -annotate +0-20 "Captura de muestra 2" "$OUT/shots/shot2.png"

# Local sample icons for the main apps
for pair in \
    "org.gimp.GIMP:#ff6b4a" \
    "org.libreoffice.LibreOffice:#2fb9b5" \
    "org.videolan.VLC:#f0a830" \
    "org.mozilla.firefox:#ff7d5e" \
    "org.kde.krita:#b47cff" \
    "org.inkscape.Inkscape:#4aa3ff" \
    "com.obsproject.Studio:#526173" \
    "org.kde.kdenlive:#35a79c" \
    "com.valvesoftware.Steam:#3d6fa8" \
    "org.blender.Blender:#e87d0d" \
    "com.bitwarden.desktop:#2c7be5" \
    "net.ankiweb.Anki:#48b0f7"
do
    id="${pair%%:*}"; col="${pair#*:}"
    letter="${id##*.}"; letter="${letter:0:1}"
    magick -size 128x128 xc:none -fill "$col" -draw "roundrectangle 10,10 118,118 28,28" \
        -fill white -gravity center -pointsize 64 -annotate +0+4 "$letter" "$OUT/icons/128x128/$id.png"
done

# Prepare test AppStream pointing to local screenshots to verify the viewer offline
python3 - "$SAMPLE" "$OUT" <<'PY'
import gzip, os, struct, subprocess, sys, tempfile
from pathlib import Path

sample, out = Path(sys.argv[1]), Path(sys.argv[2])
xml = gzip.decompress(sample.read_bytes()).decode("utf-8")
shot1 = str(out / "shots/shot1.png")
shot2 = str(out / "shots/shot2.png")

# Inject local screenshots into GIMP and Firefox (always safe in AppArt)
import re
for aid in ("org.gimp.GIMP", "org.mozilla.firefox", "org.libreoffice.LibreOffice", "org.kde.krita", "org.videolan.VLC"):
    marker = f"<id>{aid}</id>"
    if marker in xml:
        idx = xml.index(marker)
        end = xml.index("</component>", idx)
        block = xml[idx:end]
        block = re.sub(r"<screenshots>.*?</screenshots>", "", block, flags=re.S)
        local_shots = (
            f"<screenshots>"
            f"<screenshot type=\"default\"><caption xml:lang=\"es\">Espacio de trabajo principal</caption>"
            f"<image type=\"source\">{shot1}</image><image type=\"thumbnail\" width=\"960\">{shot1}</image></screenshot>"
            f"<screenshot><caption xml:lang=\"es\">Herramientas y capas</caption>"
            f"<image type=\"source\">{shot2}</image><image type=\"thumbnail\" width=\"960\">{shot2}</image></screenshot>"
            f"</screenshots>"
        )
        xml = xml[:idx] + block + local_shots + xml[end:]

with gzip.open(out / "appstream.xml.gz", "wb", compresslevel=6) as g:
    g.write(xml.encode("utf-8"))

# Create a test AppImage (non-executable) and a fake .exe for file tests
with tempfile.TemporaryDirectory() as td:
    ad = Path(td) / "AppDir"
    ad.mkdir()
    (ad / "dibujo.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=ProbeDrawing\nComment=Editor ligero en AppImage\n"
        "Exec=dibujo %f\nIcon=dibujo\nCategories=Graphics;\nX-AppImage-Version=2.1\n"
    )
    (ad / "dibujo.png").write_bytes((out / "icons/128x128/org.kde.krita.png").read_bytes())
    sq = Path(td) / "app.sqsh"
    subprocess.run(["mksquashfs", str(ad), str(sq), "-quiet", "-noappend"], check=True)
    head = bytearray(64)
    head[0:4] = b"\x7fELF"; head[4] = 2; head[5] = 1; head[8:11] = b"AI\x02"
    struct.pack_into("<Q", head, 0x28, 64)
    ai = out / "descargas/ProbeDrawing-2.1.AppImage"
    ai.write_bytes(bytes(head) + sq.read_bytes())
    os.chmod(ai, 0o644)

(out / "descargas/PhotoshopSetup2026.exe").write_bytes(b"MZ\x90\x00" + b"\x00" * 64)
(out / "descargas/prueba.flatpakref").write_text(
    "[Flatpak Ref]\nName=org.videolan.VLC\nTitle=VLC\nUrl=https://example.org/repo/\nBranch=stable\n"
)
PY
