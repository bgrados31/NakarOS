#!/usr/bin/env bash
# What Nako does with files, memories, Downloads, and bottles. All in a fake home.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")"
source ../tools.sh; with ffmpeg jq libarchive poppler-utils
: "${NAKAR_BIN:?}"
house=$(mktemp -d); trap 'rm -rf -- "$house"' EXIT
: "${NAKAR_PDFIUM:=$(nix build --no-link --print-out-paths "$(nix eval --raw --impure --expr "(builtins.getFlake (toString $(cd ../.. && pwd))).inputs.nixpkgs.outPath")#pdfium")/lib/libpdfium.so}"; export NAKAR_PDFIUM
export HOME=$house XDG_DATA_HOME=$house/d XDG_STATE_HOME=$house/e XDG_CACHE_HOME=$house/c XDG_CONFIG_HOME=$house/f NAKAR_BOTTLES=$house/mar
mkdir -p "$house/mar" "$house/Descargas" "$house/x"; ok=0; bad=0
nk() { "$NAKAR_BIN" "$@" | tail -1; }
is() { local q=$1 e=$2 s=$3; shift 3; local r; r=$(jq -r "$e" <<<"$s" 2>/dev/null); if [[ $r == "$1" ]]; then ok=$((ok + 1)); echo "  ✔ $q"; else bad=$((bad + 1)); echo "  ✘ $q  (wanted “$1”, got “$r”: ${s:0:300})"; fi; }
holds() { local q=$1; shift; if "$@"; then ok=$((ok + 1)); echo "  ✔ $q"; else bad=$((bad + 1)); echo "  ✘ $q"; fi; }
f() { ffmpeg -v error -y "$@"; }
side() { ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=p=0 "$1"; }

echo "── archivos"
x=$house/x
f -f lavfi -i "testsrc2=s=4000x3000,noise=alls=20" -frames:v 1 -q:v 2 "$x/playa del sol.jpg"
f -f lavfi -i "color=red@0.5:s=2400x400,format=rgba" -frames:v 1 "$x/marca.png"
f -f lavfi -i "testsrc2=s=1920x1080:d=3:r=25" -f lavfi -i "sine=440:d=3" -c:v libx264 -crf 8 -preset ultrafast -c:a aac "$x/-video.mp4"
f -f lavfi -i "testsrc2=s=640x360:d=1" -an "$x/mudo.mp4"
f -f lavfi -i "sine=440:d=2" "$x/tono.wav"
before=$(cd "$x" && sha256sum -- *)
is "una foto se puede achicar, cambiar o mandar" '.can|join(" ")' "$(nk errand look "$x/playa del sol.jpg")" "shrink png pdf zip bottle"
is "varias, achicar, juntar o comprimir" '.can|join(" ")' "$(nk errand look "$x/playa del sol.jpg" "$x/marca.png")" "shrink pdf zip"
is "un vídeo" '.can|join(" ")' "$(nk errand look "$x/-video.mp4")" "shrink sound gif zip"
r=$(nk errand make shrink "$x/playa del sol.jpg"); is "achica la foto" .ok "$r" true
holds "next to it with another name" test -f "$x/playa del sol (pequeña).jpg"
holds "at the exact size" test "$(side "$x/playa del sol (pequeña).jpg")" = 1920,1440
is "y dice cuánto pesa ahora" '.now < .before' "$r" true
nk errand make shrink "$x/marca.png" >/dev/null; holds "transparency is preserved" test "$(side "$x/marca (pequeña).webp")" = 1920,320
nk errand make jpg "$x/marca.png" >/dev/null; holds "pasa a JPG" test -s "$x/marca.jpg"
nk errand make pdf "$x/playa del sol.jpg" "$x/marca.png" >/dev/null; holds "combines photos into a PDF" test "$(pdfinfo "$x/Todo junto.pdf" | awk '/^Pages/{print $2}')" = 2
nk errand make pdf "$x/marca.png" >/dev/null; holds "or a single one" test -s "$x/marca.pdf"
is "un PDF pasa a fotos" '.files|length' "$(nk errand make images "$x/Todo junto.pdf")" 1
holds "one per page, in its folder" test "$(ls "$x/Todo junto" | wc -l)" = 2
r=$("$NAKAR_BIN" errand make shrink "$x/-video.mp4"); is "achica un vídeo" .ok "$(tail -1 <<<"$r")" true
holds "and reports progress" grep -q progress <<<"$r"
holds "a 1280" test "$(side "$x/-video (pequeño).mp4" | head -1 | tr -d '\n')" = 1280,720
is "saca el sonido" .ok "$(nk errand make sound "$x/-video.mp4")" true
is "si no lo hay, lo dice" .ok "$(nk errand make sound "$x/mudo.mp4")" false
is "hace un GIF" .ok "$(nk errand make gif "$x/mudo.mp4")" true
is "un audio a MP3" .ok "$(nk errand make mp3 "$x/tono.wav")" true
nk errand make zip "$x/-video.mp4" "$x/tono.wav" "$x/Todo junto" >/dev/null; holds "compresses files and folders" test "$(bsdtar -tf "$x/Comprimido.zip" | grep -c .)" -ge 4
nk errand make zip "$x/tono.wav" "$x/marca.png" >/dev/null; holds "without overwriting existing files" test -f "$x/Comprimido (2).zip"
is "lo que no sabe, lo dice" .ok "$(nk errand make gif "$x/tono.wav")" false
holds "originals remain intact" sha256sum --quiet -c <(sed "s# [ *]#  $x/#" <<<"$before")
holds "leaves nothing half-done" test -z "$(ls -A "$house/c/nakar/errands")"

echo "── recuerdos"
r=$(nk memories save "el pasaporte está en el cajón azul"); is "guarda" .memory.text "$r" "El pasaporte está en el cajón azul"
is "y lo encuentra" '.found[0].text' "$(nk memories search "¿dónde está mi pasaporte?")" "El pasaporte está en el cajón azul"
is "lo que no sabe, no lo inventa" '.found|length' "$(nk memories search "¿dónde está la aspiradora?")" 0
is "no guarda contraseñas" .ok "$(nk memories save "mi contraseña es gato_22")" false
holds "only readable by its owner" test "$(stat -c %a "$house/d/nakar/memories.json")" = 600
q=$(nk memories remove "$(jq -r .memory.id <<<"$r")" | jq -c .removed); is "olvida" '.memories|length' "$(nk memories list)" 0
nk memories restore "$q" >/dev/null; is "y se arrepiente" '.memories[0].text' "$(nk memories list)" "El pasaporte está en el cajón azul"

echo "── descargas"
touch "$house/Descargas/"{foto.jpg,nota.pdf,peli.mkv.part,cosa}
is "mira sin tocar" .howmany "$(nk downloads look)" 3
is "ordena" .moved "$(nk downloads sort)" 3
holds "each file in its folder" test -f "$house/Descargas/Imágenes/foto.jpg"
is "y lo deja como estaba" .moved "$(nk downloads undo)" 3
holds "no empty folders" test "$(ls "$house/Descargas" | wc -l)" = 4

echo "── botellas"
yo=$(id -un)
nk bottle people >/dev/null; holds "has its shore, and nobody sees inside" test "$(stat -c %a "$house/mar/$yo")" = 1733
jq -n --arg f "$x/playa del sol.jpg" '{to: "me", text: "Hola, yo", paper: "sea", photo: $f}' | nk bottle send >/dev/null
r=$(nk bottle collect); is "llega" '.fresh|length' "$r" 1
c=$(nk bottle read "$(jq -r '.fresh[0].id' <<<"$r")"); is "se lee" .letter.text "$c" "Hola, yo"
holds "with its photo, and without original metadata" test "$(side "$(jq -r .letter.photo <<<"$c")")" = 1600,1200
is "una vez leída, ya no es nueva" '.fresh|length' "$(nk bottle collect)" 0
jq -n --argjson a $((($(date +%s) + 86400) * 1000)) '{to: "me", text: "secreto", opens: $a}' | nk bottle send >/dev/null
r=$(nk bottle collect); is "la de mañana no sale hoy" '.fresh|length' "$r" 0; is "pero sabe que viene" '.next > 0' "$r" true
l=$(nk bottle list); is "ni se puede ver lo que dice" '[.letters[]|select(.closed)][0].text' "$l" ""
is "ni abrirla antes" .ok "$(nk bottle read "$(jq -r '[.letters[]|select(.closed)][0].id' <<<"$l")")" false
r=$(jq -n '{to: "file", text: "Para lejos", signature: "Ana"}' | nk bottle send); a=$(jq -r .file <<<"$r")
holds "for sending far away, a file" test -s "$a"
i=$(nk bottle open "$a"); is "que se abre" .letter.text "$(nk bottle read "$(jq -r .id <<<"$i")")" "Para lejos"
echo '{"bottle":1,"text":"de otra persona"}' >"$house/mar/$yo/zz.bottle"; r=$(nk bottle collect); is "recoge lo que le echan" '.fresh|length' "$r" 1
echo rubbish >"$house/mar/$yo/mala.bottle"; nk bottle collect >/dev/null; holds "and discards junk" test -z "$(ls -A "$house/mar/$yo")"
is "quien no está no puede recibir" .ok "$(echo '{"to":"nobody-thus","text":"x"}' | nk bottle send)" false
echo; echo "$ok passed, $bad failed"; exit $((bad > 0))
