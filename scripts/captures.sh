#!/usr/bin/env bash
# Screenshots for the README and the web page, on a separate desktop with a fake account. Usage: captures.sh OUTPUT [en|es]
# Requires magick, ffmpeg, and python3.
set -euo pipefail
cd "$(dirname "$0")/.."; out=${1:?Missing output folder}; language=${2:-en}
# What the made-up person has, in their language: English|Spanish
w() { if [[ $language = es ]]; then echo "${1#*|}"; else echo "${1%%|*}"; fi; }
desktop=$(w "Desktop|Escritorio") downloads=$(w "Downloads|Descargas") documents=$(w "Documents|Documentos") music=$(w "Music|Música") pictures=$(w "Pictures|Imágenes") videos=$(w "Videos|Vídeos")
coast=$(w "Coast|Costa") trip=$(w "Trip|Viaje") work=$(w "Work|Trabajo") book=$(w "Tales from the bay|Cuentos de la bahía")
C=$(mktemp -d); trap 'rm -rf -- "$C"' EXIT
wallpapers=$PWD/themes/tide/wallpapers
mkdir -p "$C"/{.config,.local/state/nakar,"$pictures"/{"$coast","$trip"},"$music"/{A,B,C},"$documents/$work","$downloads","$videos","$desktop",.t}
for d in "DESKTOP=$desktop" "DOWNLOAD=$downloads" "DOCUMENTS=$documents" "MUSIC=$music" "PICTURES=$pictures" "VIDEOS=$videos"; do echo "XDG_${d%=*}_DIR=\"\$HOME/${d#*=}\""; done >"$C/.config/user-dirs.dirs"
# Photos: crops of our own wallpapers, with spread-out dates
chunk() { magick "$wallpapers/$1.jpg" -gravity "$2" -crop "$3"+0+0 +repage -resize 1400x1400 ${5:+-modulate "$5"} -quality 88 "$C/$4"; }
n=0; for f in aurora silk sunset lagoon pearl spring-tide abyss; do for g in northwest:1500x1000 southeast:1000x1400 center:1800x1000; do
    n=$((n + 1)); m=$((n % 5)); chunk "$f" "${g%:*}" "${g#*:}" "$pictures/$([[ $m = 1 ]] && echo "$coast/"; [[ $m = 2 ]] && echo "$trip/")IMG_2026$(printf %02d $((12 - n / 4)))$(printf %02d $((n + 3)))_1${m}2000.jpg" "100,$((95 + n)),$((90 + n))" &
done; done; wait
one() { ffmpeg -loglevel error -nostdin -y -f lavfi -i "sine=f=$((200 + $3 * 40)):d=$((150 + $3 * 23))" -i "$C/.t/$1.jpg" -map 0 -map 1 -c:v copy -b:a 32k -id3v2_version 3 -disposition:v attached_pic \
    -metadata title="$4" -metadata artist="$5" -metadata album="$6" -metadata album_artist="$5" -metadata track="$3" -metadata genre=Indie -metadata date=2026 "$C/$music/$2/$3 $4.mp3"; }
chunk sunset center 1200x1200 .t/a.jpg; chunk aurora center 1200x1200 .t/b.jpg; chunk abyss center 1200x1200 .t/c.jpg
i=0; for t in "Dawn|Alba" "Mist|Bruma" "Deep cove|Cala honda" "Swell|Marejada" "Shore|Orilla"; do i=$((i + 1)); one a A $i "$(w "$t")" "Marina Sol" "$(w "Shore|Orilla")" & done
i=0; for t in "Lighthouse|Faro" "Dock|Dársena" "Breakwater|Espigón" "Windward|Barlovento"; do i=$((i + 1)); one b B $i "$(w "$t")" "Teo Rivas" "$(w "Harbor|Puerto")" & done
i=0; for t in "Seabed|Fondo" "Current|Corriente" "Mother-of-pearl|Nácar"; do i=$((i + 1)); one c C $i "$(w "$t")" "Nadir" "$(w "Abyss|Abismo")" & done; wait
printf '[00:00.00]%s\n[00:06.00]%s\n[00:12.00]%s\n[00:18.00]%s\n' "$(w "Dawn breaks over a quiet sea|Amanece sobre el mar en calma")" "$(w "The waves bring notes of pearl|Las olas traen notas de nácar")" "$(w "Slowly it all comes back to shore|Todo vuelve despacio a la orilla")" "$(w "And the light stays on the sand|Y se queda la luz en la arena")" >"$C/$music/A/1 $(w "Dawn|Alba").lrc"
magick "$wallpapers/silk.jpg" -resize 1240x -crop 1240x760+0+0 +repage -gravity center -font "$PWD/themes/tide/fonts/Figtree-Bold.ttf" -fill '#17324a' -pointsize 84 -annotate +0-40 "$book" \
    -background '#fbf8f3' -gravity north -extent 1240x1754 -font "$PWD/themes/tide/fonts/Figtree-Regular.ttf" -fill '#444' -pointsize 30 -interline-spacing 16 \
    -annotate +0+900 "$(w $'The tide came in before the sun. On the shore it left\nshells, a lit lantern, and the trail of two steps\nwalking away towards the lighthouse.|La marea subió antes que el sol. En la orilla quedaron\nconchas, un farol encendido y el rastro de dos pasos\nque se alejaban hacia el faro.')" "$C/.t/p.png"
magick "$C/.t/p.png" "$C/.t/p.png" "$C/.t/p.png" "$C/$documents/$book.pdf"
for f in "Budget 2027.ods|Presupuesto 2027.ods" "Work/December report.docx|Trabajo/Informe de diciembre.docx" "Shopping list.txt|Lista de la compra.txt"; do echo 1 >"$C/$documents/$(w "$f")"; done
cp "$C/$documents/$book.pdf" "$C/$downloads/"
printf '[General]\ncount=3\nrules=1,2,3\n[1]\nDescription=app\nposition=210,96\npositionrule=3\nsize=1180,770\nsizerule=3\nwmclass=org\\.nakar\\.(?!calculator|clock).*\nwmclassmatch=3\n[2]\nDescription=clock\nposition=130,150\npositionrule=2\nwmclass=org.nakar.clock\nwmclassmatch=1\n[3]\nDescription=calculator\nposition=1130,300\npositionrule=2\nwmclass=org.nakar.calculator\nwmclassmatch=1\n' >"$C/.config/kwinrulesrc"
echo "{\"met\":true,\"day\":\"$(date +%F)\"}" >"$C/.local/state/nakar/mascot.json"      # Nako has already introduced itself and wished a good day
mkdir -p "$C/.local/share/applications"; cp apps/*/*.desktop "$C/.local/share/applications/"; python3 scripts/desktop-texts.py languages "$C"/.local/share/applications/*.desktop
rm -rf -- "${C:?}/.t"
[[ -z ${GST_PLUGIN_SYSTEM_PATH_1_0:-} ]] || echo "export GST_PLUGIN_SYSTEM_PATH_1_0=$GST_PLUGIN_SYSTEM_PATH_1_0" >"$C.steps"
printf 'MUSIC=%q PICTURES=%q DOCUMENTS=%q COAST=%q BOOK=%q ASK=%q THEME=%q SONG=%q\n' "$music" "$pictures" "$documents" "$coast" "$book" "$(w "remind me in 20 minutes to water the plants|recuérdame en 20 minutos regar las plantas")" "$(w "Breeze|Brisa")" "1 $(w "Dawn|Alba")" >>"$C.steps"
cat >>"$C.steps" <<'X'
exec 3>"$OUT/$MODE-log.txt"
export NAKAR_MUSIC_SINK=fakesink NAKAR_MUSIC_NO_MPRIS=1; printf %s "$NAKAR_DATA/themes/tide" >"$HOME/.local/state/nakar/theme"
ipc2() { quickshell ipc --newest -p "$NAKAR_DATA/apps/$1/shell.qml" call "$@" >&3 2>&1; }
# Nako greets and comments when it likes: say nothing, and let it get back to its place
calm() { ipc mascot quiet; ipc mascot home; sleep 1.6; }
app() { local n=$1 s=$2; shift 2; setsid "$NAKAR_BIN" app "$@" >&3 2>&1 & P=$!; sleep "$s"; [ -z "${before:-}" ] || { eval "$before"; sleep "${settle:-1.5}"; }; calm; photo "$n"; kill -- -$P 2>/dev/null; sleep .6; before=; }
sleep 3; calm; photo desktop
ipc launcher toggle; sleep 1.5; photo start; ipc launcher toggle; sleep .5; calm
ipc panel open control; sleep 1.5; photo control; ipc panel open control; sleep .5
ipc mascot call; sleep 3; ipc mascot ask "$ASK"; sleep 3; photo nako; ipc mascot home; sleep 1.5
# Its own disk, not the ones of the computer where this runs
mkdir -p "$HOME/bin"; printf '#!/bin/sh\necho %s\n' "'{\"blockdevices\":[]}'" >"$HOME/bin/lsblk"; chmod +x "$HOME/bin/lsblk"
printf '#!/bin/sh\necho "[]"\n' >"$HOME/bin/curl"; chmod +x "$HOME/bin/curl"      # and no internet: no one else's logos
export PATH="$HOME/bin:$PATH"
rules() { sed -i "$1" "$HOME/.config/kwinrulesrc"; busctl --user call org.kde.KWin /KWin org.kde.KWin reconfigure >/dev/null; sleep .5; }
open() { setsid "$NAKAR_BIN" app "$@" >&3 2>&1 & O="${O:-} -$!"; }
rules 's/^position=210,96/position=110,90/; s/^size=1180,770/size=1040,700/'; open gallery; sleep 4
rules 's/^position=110,90/position=640,250/; s/^size=1040,700/size=860,600/'; open music; sleep 6; calm; photo windows; kill -- $O 2>/dev/null; sleep .6
rules 's/^position=640,250/position=210,96/; s/^size=860,600/size=1180,770/'
app files 4 files "$HOME/$PICTURES"
app gallery 5 gallery
app music 6 music
app player 6 player "$HOME/$MUSIC/A/$SONG.mp3"
app documents 4 documents "$HOME/$DOCUMENTS/$BOOK.pdf"
before='ipc2 settings open appearance'; app settings 4 settings
before='ipc2 settings open themes'; app themes 4 settings
"$NAKAR_BIN" desktop themes create tide "$THEME" >&3 2>&1
before='ipc2 settings open "themes:edit:${THEME,,}"'; settle=5; app creator 5 settings
X
trap 'rm -rf -- "$C" "$C.steps" "$C.qml"' EXIT
export NAKAR_BIN=${NAKAR_BIN:-}; [[ -n $NAKAR_BIN ]] || NAKAR_BIN=$(nix build .#nakar --no-link --print-out-paths)/bin/nakar
if [[ $language = en ]]; then      # the made-up computer speaks Spanish
    export NAKAR_REHEARSAL="$C.qml"
    sed 's/Altavoces/Speakers/g; s/Auriculares de Ana/Headphones/g; s/"Casa"/"Home"/g; s/"Reproductor"/"Player"/g; s/"Primera luz"/"First light"/' tests/base/rehearsal/System.qml >"$NAKAR_REHEARSAL"
fi
source tests/language.sh; NAKAR_LANGUAGE=$(w "en_US.UTF-8|es_ES.UTF-8"); export LANG=$NAKAR_LANGUAGE LC_ALL=$NAKAR_LANGUAGE; screens; export QT_PLUGIN_PATH=$NAKAR_QT_PLUGINS QT_QPA_GENERIC_PLUGINS=nakarlanguage
USER=Ana LIMIT=${LIMIT:-240} NAKAR_STEPS="$C.steps" NAKAR_HOME="$C" scripts/nakar-theme test tide "$out"
