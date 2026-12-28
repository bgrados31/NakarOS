#!/usr/bin/env bash
# The desktop in a virtual KWin, with a fake home folder and a fake computer (rehearsal/System.qml).
# Usage: session.sh OUTPUT <<<steps    MODE=dark|light THEME=folder LEVEL=complete|balanced|light SIZE=1400x860 SCALE=1 REAL=1 (real computer)
#   MEDIA=1: real music (MPRIS) with the rest of the computer faked. NAKAR_LANGUAGE and NAKAR_LANGUAGE_QT: in another language, as in tests/apps.
#   ENTERS=1: as if the person had just signed in.
#   SESSION_ENV="A=1 B=2": more variables for the session, as in performance.sh.
#   VOICE=1: a fake ear (rehearsal/voice.sh) that "hears" whatever is in ~/said.
# In the steps: ipc TARGET FUNCTION [ARGS] · photo NAME · key · click · relocate · drag · notifies · check/equal/si (see common.sh)
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd); mkdir -p "$1"; out=$(realpath "$1"); size=${SIZE:-1400x860}
W=$(mktemp -d); trap 'chmod -R u+w "$W"; rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"; mkdir -p "$W"/{.config,.cache,.local/state/nakar,.local/share/kglobalaccel,.local/share/applications,bin,Documentos}
ln -s "$(command -v "${NAKAR_BIN:-nakar}")" "$W/bin/nakar"
cp "$repo"/apps/*/*.desktop "$W/.local/share/applications/" 2>/dev/null || true
mkdir -p "$W/.local/share/icons/hicolor/scalable/apps"; cp "$repo"/brand/icons/*.svg "$W/.local/share/icons/hicolor/scalable/apps/"; cp "$repo/brand/symbol-nacre.svg" "$W/.local/share/icons/hicolor/scalable/apps/org.nakar.bienvenida.svg"
# Its folders, as in any home: without this there is no Downloads to watch
mkdir -p "$W/Descargas"; echo 'XDG_DOWNLOAD_DIR="$HOME/Descargas"' >"$W/.config/user-dirs.dirs"
# KWin's effects, on and off as the system leaves them
{ echo "[Plugins]"; sed -n 's/^ *Plugins = { \(.*\) };$/\1/p' "$repo/nix/nakaros.nix" | tr ';' '\n' | tr -d ' ' | grep .; } >"$W/.config/kwinrc"
# Always the same pinned apps: so clicks land where the steps say even if defaults change
echo '{"terminal":true}' >"$W/.local/state/nakar/moved.json"      # Konsole stays pinned: the steps use it
mkdir -p "$W/.config/nakar"; echo '["org.nakar.files","brave-browser","firefox","org.nakar.gallery","org.kde.konsole"]' >"$W/.config/nakar/pinned.json"
if [[ -n ${MODE:-} ]]; then echo "$MODE" >"$W/.local/state/nakar/mode-now"; echo "{\"mode\":\"$MODE\"}" >"$W/.local/state/nakar/mode"; fi
[[ -n ${THEME:-} ]] && printf %s "$(realpath "$THEME")" >"$W/.local/state/nakar/theme"
cp "$repo/base/nakar-shortcuts.desktop" "$W/.local/share/kglobalaccel/"
python3 "$repo/scripts/desktop-texts.py" "$repo/languages" "$W"/.local/share/{applications/org.nakar.*,kglobalaccel/nakar-shortcuts}.desktop
data=$W/.data; mkdir "$data"; cp -r "$repo"/{base,components,themes,apps,lock} "$data/"
[[ -n ${REAL:-} ]] || cp "$repo/tests/base/rehearsal/System.qml" "$data/base/System.qml"
[[ -n ${REAL:-} ]] || cp "$repo/tests/base/rehearsal/Keeper.qml" "$data/base/Keeper.qml"
if [[ -n ${MEDIA:-} ]]; then
    chunk() { awk '/readonly property QtObject media:/ {d=1} d {print} d && /^    }$/ {exit}' "$1"; }
    chunk "$repo/base/System.qml" >"$W/media"
    awk -v f="$W/media" '/readonly property QtObject media:/ {while ((getline l < f) > 0) print l; d=1} !d {print} d && /^    }$/ {d=0}' "$repo/tests/base/rehearsal/System.qml" >"$data/base/System.qml"
    sed -i '0,/^import /s//import Quickshell.Services.Mpris\nimport /' "$data/base/System.qml"
fi
# NakarOS versions: this one is 0.1.1 and nothing is pending. BEFORE=0.1.0: until yesterday it had another
cp -r "$repo/tests/versions" "$W/.versions"; echo '{"state":"idle"}' >"$W/.versions/update.json"
[[ -z ${BEFORE:-} ]] || echo "{\"met\":true,\"day\":\"$(date +%F)\",\"running\":\"$BEFORE\"}" >"$W/.local/state/nakar/mascot.json"
cat "$repo/tests/base/common.sh" - >"$W/steps"
systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec="${LIMIT:-55}" -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$W/bin:${TOOLS:+$TOOLS/bin:}$PATH" HOME="$W" \
    XDG_RUNTIME_DIR="$W/run" XDG_CONFIG_HOME="$W/.config" XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" XDG_STATE_HOME="$W/.local/state" \
    NAKAR_VERSIONS_DIR="$W/.versions" NAKAR_UPDATE_STATE="$W/.versions/update.json" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-e LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 NAKAR_LEVEL="${LEVEL:-complete}" ${SESSION_ENV:-} ${ENTERS:+NAKAR_SESSION=1} ${VOICE:+NAKAR_VOICE_ENGINE="$repo/tests/base/rehearsal/voice.sh"} ${NAKAR_VOICE:+NAKAR_VOICE="$NAKAR_VOICE" NAKAR_VOICE_MICRO="${NAKAR_VOICE_MICRO:-}" NAKAR_VOICE_SPEAKER="${NAKAR_VOICE_SPEAKER:-}"} \
    NAKAR_DATA="$data" QML2_IMPORT_PATH="$data/components:${NAKAR_QML:+$NAKAR_QML:}/run/current-system/sw/lib/qt-6/qml" \
    LANG="$NAKAR_LANGUAGE" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" QT_PLUGIN_PATH="$NAKAR_QT_PLUGINS" \
    OUT="$out" SCREENS="${SCREENS:-1}" SCALE="${SCALE:-1}" WIDTH="${size%x*}" HEIGHT="${size#*x}" REPO="$repo" dbus-run-session -- bash -u -s 2>"$out/bus.log" <<'X'
ulimit -c 0
kwin_wayland --virtual --output-count $SCREENS --width $WIDTH --height $HEIGHT --socket $WAYLAND_DISPLAY >$OUT/kwin.log 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 100); do [ -S $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ] && break; sleep .1; done
[ "$SCALE" = 1 ] || kscreen-doctor "output.1.scale.$SCALE" >/dev/null 2>&1      # the mouse of the steps counts in points: 1536x864 at 1.25
python3 "$REPO/tests/apps/control.py" hold >"$HOME/plugged" 2>/dev/null &     # see control.py
for i in $(seq 50); do [ -s "$HOME/plugged" ] && break; sleep .1; done
${NAKAR_LANGUAGES:+env QT_QPA_GENERIC_PLUGINS=nakarlanguage} quickshell -p $NAKAR_DATA/base/shell.qml >$OUT/shell.log 2>&1 & Q=$!
for i in $(seq 80); do quickshell ipc --pid $Q call theme status 2>/dev/null | grep -q '"name"' && break; sleep .1; done; sleep .8
# Under load it takes longer to paint, and an early click is lost: wait until it stops working
consumption() { awk '{print $14 + $15}' /proc/$Q/stat 2>/dev/null || echo 0; }
for i in $(seq 25); do a=$(consumption); sleep .2; [ $(($(consumption) - a)) -lt 6 ] && break; done
. $HOME/steps
# anything depending on the real computer (portal, audio, video without GPU) does not count
sed 's/\x1b\[[0-9;]*m//g' $OUT/shell.log | grep -E 'WARN|ERROR|caused' | grep -vE 'portal|requires absolute|quickshell.io.socket|PulseAudio|pipewire|eglCreate|textures for frame|Immediate exit' | sort | uniq -c | cut -c1-240 | head -8
X
