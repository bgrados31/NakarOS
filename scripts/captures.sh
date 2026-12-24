#!/usr/bin/env bash
# README screenshots, on a separate desktop with a fake account. Usage: captures.sh OUTPUT
# Requires magick and ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."; out=${1:?Missing output folder}
C=$(mktemp -d); trap 'rm -rf -- "$C"' EXIT
wallpapers=$PWD/themes/tide/wallpapers
mkdir -p "$C"/{.config,Imágenes/{Costa,Viaje},Música/{A,B,C},Documentos/Trabajo,Descargas,Vídeos,Escritorio,.t}
for d in DESKTOP=Escritorio DOWNLOAD=Descargas DOCUMENTS=Documentos MUSIC=Música PICTURES=Imágenes VIDEOS=Vídeos; do echo "XDG_${d%=*}_DIR=\"\$HOME/${d#*=}\""; done >"$C/.config/user-dirs.dirs"
# Photos: crops of our own wallpapers, with spread-out dates
chunk() { magick "$wallpapers/$1.jpg" -gravity "$2" -crop "$3"+0+0 +repage -resize 1400x1400 ${5:+-modulate "$5"} -quality 88 "$C/$4"; }
n=0; for f in aurora silk sunset lagoon pearl spring-tide abyss; do for g in northwest:1500x1000 southeast:1000x1400 center:1800x1000; do
    n=$((n + 1)); m=$((n % 5)); chunk "$f" "${g%:*}" "${g#*:}" "Imágenes/$([[ $m = 1 ]] && echo Costa/; [[ $m = 2 ]] && echo Viaje/)IMG_2026$(printf %02d $((12 - n / 4)))$(printf %02d $((n + 3)))_1${m}2000.jpg" "100,$((95 + n)),$((90 + n))" &
done; done; wait
one() { ffmpeg -loglevel error -nostdin -y -f lavfi -i "sine=f=$((200 + $3 * 40)):d=$((150 + $3 * 23))" -i "$C/.t/$1.jpg" -map 0 -map 1 -c:v copy -b:a 32k -id3v2_version 3 -disposition:v attached_pic \
    -metadata title="$4" -metadata artist="$5" -metadata album="$6" -metadata album_artist="$5" -metadata track="$3" -metadata genre=Indie -metadata date=2026 "$C/Música/$2/$3.mp3"; }
chunk sunset center 1200x1200 .t/a.jpg; chunk aurora center 1200x1200 .t/b.jpg; chunk abyss center 1200x1200 .t/c.jpg
i=0; for t in "Alba" "Bruma" "Cala honda" "Marejada" "Shore"; do i=$((i + 1)); one a A $i "$t" "Marina Sol" "Shore" & done
i=0; for t in "Faro" "Dársena" "Espigón" "Barlovento"; do i=$((i + 1)); one b B $i "$t" "Teo Rivas" "Puerto" & done
i=0; for t in "Background" "Corriente" "Nácar"; do i=$((i + 1)); one c C $i "$t" "Nadir" "Abismo" & done; wait
printf '[00:00.00]Amanece sobre el mar en calma\n[00:06.00]Las olas traen notas de nácar\n[00:12.00]Todo vuelve despacio a la orilla\n[00:18.00]Y se queda la luz en la arena\n' >"$C/Música/A/1.lrc"
magick "$wallpapers/silk.jpg" -resize 1240x -crop 1240x760+0+0 +repage -gravity center -font "$PWD/themes/tide/fonts/Figtree-Bold.ttf" -fill '#17324a' -pointsize 84 -annotate +0-40 'Cuentos de la bahía' \
    -background '#fbf8f3' -gravity north -extent 1240x1754 -font "$PWD/themes/tide/fonts/Figtree-Regular.ttf" -fill '#444' -pointsize 30 -interline-spacing 16 \
    -annotate +0+900 'La marea subió antes que el sol. En la orilla quedaron\nconchas, un farol encendido y el rastro de dos pasos\nque se alejaban hacia el faro.' "$C/.t/p.png"
magick "$C/.t/p.png" "$C/.t/p.png" "$C/.t/p.png" "$C/Documentos/Cuentos de la bahía.pdf"
for f in "Presupuesto 2027.ods" "Trabajo/Informe de diciembre.docx" "Lista de la compra.txt"; do echo Hola >"$C/Documentos/$f"; done
cp "$C/Documentos/Cuentos de la bahía.pdf" "$C/Descargas/"
printf '[General]\ncount=3\nrules=1,2,3\n[1]\nDescription=app\nposition=210,96\npositionrule=2\nsize=1180,770\nsizerule=2\nwmclass=org\\.nakar\\.(?!calculator|clock).*\nwmclassmatch=3\n[2]\nDescription=clock\nposition=130,150\npositionrule=2\nwmclass=org.nakar.clock\nwmclassmatch=1\n[3]\nDescription=calculator\nposition=900,220\npositionrule=2\nwmclass=org.nakar.calculator\nwmclassmatch=1\n' >"$C/.config/kwinrulesrc"
rm -rf -- "${C:?}/.t"
cat >"$C.steps" <<'X'
exec 3>"$OUT/$MODE-log.txt"
export NAKAR_MUSIC_SINK=fakesink NAKAR_MUSIC_NO_MPRIS=1; printf %s "$NAKAR_DATA/themes/tide" >"$HOME/.local/state/nakar/theme"
ipc2() { quickshell ipc --newest -p "$NAKAR_DATA/apps/$1/shell.qml" call "$@" >&3 2>&1; }
app() { local n=$1 s=$2; shift 2; setsid "$NAKAR_BIN" app "$@" >&3 2>&1 & P=$!; sleep "$s"; [ -z "${before:-}" ] || { eval "$before"; sleep 1.5; }; photo "$n"; kill -- -$P 2>/dev/null; sleep .6; before=; }
photo desktop
ipc launcher toggle; sleep 1.2; photo start; ipc launcher toggle; sleep .5
ipc panel open control; sleep 1.2; photo control; ipc panel open control; sleep .5
setsid "$NAKAR_BIN" app clock >&3 2>&1 & A=$!; setsid "$NAKAR_BIN" app calculator >&3 2>&1 & B=$!; sleep 3; photo windows; kill -- -$A -$B 2>/dev/null; sleep .6
app gallery 5 gallery
app photo 4 gallery "$HOME/Imágenes/Costa/$(ls "$HOME/Imágenes/Costa" | head -1)"
app music 6 music
app player 6 player "$HOME/Música/A/1.mp3"
app documents 4 documents "$HOME/Documentos/Cuentos de la bahía.pdf"
before='ipc2 settings open appearance'; app settings 4 settings
X
trap 'rm -rf -- "$C" "$C.steps"' EXIT
export NAKAR_BIN; NAKAR_BIN=$(nix build .#nakar --no-link --print-out-paths)/bin/nakar
USER=Ana LIMIT=110 NAKAR_STEPS="$C.steps" NAKAR_HOME="$C" scripts/nakar-theme test tide "$out"
