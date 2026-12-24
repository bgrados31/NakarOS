#!/usr/bin/env bash
# Test material for the Music UI (no real audio, no internet).
set -euo pipefail
OUT="$1"
mkdir -p "$OUT/musica/Listas" "$OUT/caratulas"

# Colorful sample cover art to check dominant colors and contrast in "Now Playing"
magick -size 400x400 gradient:"#e84a5f-#2a363b" -fill white -gravity center -pointsize 48 -annotate +0+0 "SUN" "$OUT/caratulas/sol.jpg"
magick -size 400x400 gradient:"#1e88e5-#0d47a1" -fill white -gravity center -pointsize 48 -annotate +0+0 "SEA" "$OUT/caratulas/mar.jpg"
magick -size 400x400 gradient:"#43a047-#1b5e20" -fill white -gravity center -pointsize 48 -annotate +0+0 "BOSQUE" "$OUT/caratulas/bosque.jpg"
magick -size 400x400 gradient:"#fb8c00-#bf360c" -fill white -gravity center -pointsize 48 -annotate +0+0 "BRISA" "$OUT/caratulas/brisa.jpg"

make_song() {
    local file="$1" freq="$2" title="$3" artist="$4" album="$5" genre="$6" cover="$7" lyrics="$8"
    ffmpeg -y -loglevel error \
        -f lavfi -i "sine=frequency=${freq}:duration=6" \
        -i "$cover" \
        -map 0:a -map 1:v -c:a libmp3lame -b:a 128k -c:v mjpeg -id3v2_version 3 \
        -metadata title="$title" \
        -metadata artist="$artist" \
        -metadata album="$album" \
        -metadata genre="$genre" \
        -metadata date="2025" \
        -metadata "lyrics=${lyrics}" \
        "$file"
}

LYR_SUN="[00:00.00] Amanece sobre el mar en calma
[00:01.20] Las olas pintan luces de nácar
[00:02.40] Todo suena claro en la mañana
[00:03.60] Sin prisa y sin ruido de fondo
[00:04.80] Sigue el ritmo hasta el final"

make_song "$OUT/musica/01_sol.mp3" 440 "Sol de Mañana" "Estrella Local" "Amanecer" "Indie" "$OUT/caratulas/sol.jpg" "$LYR_SUN"
make_song "$OUT/musica/02_mar.mp3" 523 "Mar de Plata" "Estrella Local" "Amanecer" "Indie" "$OUT/caratulas/mar.jpg" ""
make_song "$OUT/musica/03_bosque.mp3" 392 "Bosque Vivo" "Brisa Verde" "Raíces" "Folk" "$OUT/caratulas/bosque.jpg" ""
make_song "$OUT/musica/04_brisa.mp3" 330 "Brisa de Tarde" "Estrella Local" "Horizonte" "Indie" "$OUT/caratulas/brisa.jpg" ""

cat >"$OUT/musica/Listas/Favoritas de prueba.m3u8" <<M3U
#EXTM3U
#EXTINF:6,Local Star - Morning Sun
../01_sol.mp3
#EXTINF:6,Brisa Verde - Bosque Vivo
../03_bosque.mp3
M3U

nix eval --raw --impure --expr '
  let pkgs = (builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in pkgs.lib.makeSearchPath "lib/gstreamer-1.0" (with pkgs.gst_all_1; [
    gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly
  ])
' >"$OUT/gst_path"
