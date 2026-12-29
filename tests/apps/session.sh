#!/usr/bin/env bash
# Opens an app in a virtual KWin with a made-up home folder and runs the steps that come through its input.
# Usage: session.sh APP THEME OUTPUT [FILE] <<<steps      SIZE=1480x900
# In the steps: start [FILE] · photo NAME · key EVDEV_CODE[+CODE]… · click X Y · size WIDTHxHEIGHT ·
# ipc FUNCTION [ARGS] · and the usual bash. $HOME is the made-up folder.
# NAKAR_MODE=dark: at night.
# NAKAR_LANGUAGE=en_US.UTF-8: in another language (tests/language.sh).
# TOOLS: folder with bin/ of helper programs (ffmpeg, python3). FONTS: folder of fonts. MATERIAL: folder of files.
# HOOK: an IpcHandler "qa" added to a copy of the app; the steps call it with `probe FUNCTION [ARGS]`.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd); app=$1; theme=$(realpath "$2"); mkdir -p "$3"; out=$(realpath "$3"); open=${4:-}
W=$(mktemp -d); trap 'chmod -R u+w "$W"; rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"; mkdir -p "$W"/{.config,.cache,.local/share,.local/state/nakar}
printf %s "$theme" >"$W/.local/state/nakar/theme"
[[ -n ${FONTS:-} ]] && ln -s "$(realpath "$FONTS")" "$W/.local/share/fonts"
size=${SIZE:-1480x900}; data=$repo
if [[ -n ${HOOK:-} ]]; then
    data=$W/data; mkdir "$data"; cp -r "$repo/apps" "$repo/components" "$data/"; ln -s "$repo/themes" "$data/themes"; ln -s "$repo/lock" "$data/lock"
    [[ $theme != "$repo"/themes/* ]] || printf %s "$data/themes/${theme##*/}" >"$W/.local/state/nakar/theme"
    [[ ! -f $repo/tests/apps/$app/shell.qml ]] || cp -r "$repo/tests/apps/$app" "$data/apps/"    # the component sample
    text=$(<"$data/apps/$app/shell.qml"); mark=$'    IpcHandler {\n        target: "'"$app"'"'
    [[ $text == *"$mark"* ]] || { echo 'The hook does not match the application' >&2; exit 1; }
    printf '%s\n' "${text/"$mark"/"$(<"$HOOK")"$'\n'"$(<"$repo/tests/apps/rule.qml")"$'\n'"$mark"}" >"$data/apps/$app/shell.qml"
fi
cat >"$W/.config/kwinrulesrc" <<R
[General]
count=1
rules=1
[1]
Description=app
noborder=true
noborderrule=2
position=0,0
positionrule=2
size=${size/x/,}
sizerule=2
wmclass=quickshell|org\\.nakar.*
wmclassmatch=3
R
{ printf 'WALLPAPERS=%q MATERIAL=%q\n' "${WALLPAPERS:-}" "${MATERIAL:-}"; cat; } >"$W/steps"
systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec="${LIMIT:-60}" -p TimeoutStopSec=3 env -u DISPLAY -u SESSION_MANAGER \
    -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="${TOOLS:+$TOOLS/bin:}$PATH" HOME="$W" XDG_RUNTIME_DIR="$W/run" \
    XDG_CONFIG_HOME="$W/.config" XDG_STATE_HOME="$W/.local/state" XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-a LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 \
    QML2_IMPORT_PATH="${NAKAR_QML:+$NAKAR_QML:}/run/current-system/sw/lib/qt-6/qml" NAKAR_DATA="$data" NAKAR_BIN="${NAKAR_BIN:-nakar}" \
    ${NAKAR_MODE:+"NAKAR_MODE=$NAKAR_MODE"} ${NAKAR_PDFIUM:+"NAKAR_PDFIUM=$NAKAR_PDFIUM"} LANG="$NAKAR_LANGUAGE" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" QT_PLUGIN_PATH="$NAKAR_QT_PLUGINS" OUT="$out" APP="$app" OPEN="$open" ORIGINAL="${ORIGINAL:-}" WIDTH="${size%x*}" HEIGHT="${size#*x}" REPO="$repo" \
    dbus-run-session -- bash -u -s 2>"$out/bus.log" <<'X'
ulimit -c 0
kwin_wayland --virtual --width $((WIDTH + 40)) --height $((HEIGHT + 40)) --socket $WAYLAND_DISPLAY >$OUT/kwin.log 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 100); do [ -S $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ] && break; sleep .1; done
python3 "$REPO/tests/apps/control.py" hold >"$HOME/plugged" 2>/dev/null &     # see control.py
for i in $(seq 50); do [ -s "$HOME/plugged" ] && break; sleep .1; done
photo() { spectacle -b -n -f -o "$OUT/$1.png" >/dev/null 2>&1; }
ipc() { quickshell ipc --pid $Q call "$APP" "$@" 2>&1; }
key() { python3 "$REPO/tests/apps/control.py" key "$@"; }
# answers FILE: in place of Files, something that notes what it is asked for and answers with that one. The hook gives it to the app; asks NAME TITLE looks at it
answers() {
    printf '#!/bin/sh\nprintf "%%s\\n" "$NAKAR_CHOOSE_TITLE" >>"%s"\nprintf %%s '"'"'{"paths":["%s"]}'"'"' >"$NAKAR_CHOOSE_OUTPUT"\n' "$HOME/asked" "$1" >"$HOME/files"
    chmod +x "$HOME/files"; probe filesIs "$HOME/files" >/dev/null
}
asks() { sleep .4; if [ "$(tail -1 "$HOME/asked" 2>/dev/null)" = "$2" ]; then ok "«$1» asks for a file"; else ko "«$1» asks for a file" "$(cat "$HOME/asked" 2>/dev/null)"; fi; rm -f "$HOME/asked"; }
click() { python3 "$REPO/tests/apps/control.py" click "$@"; }
double() { python3 "$REPO/tests/apps/control.py" double "$@"; }
triple() { python3 "$REPO/tests/apps/control.py" triple "$@"; }
drag() { python3 "$REPO/tests/apps/control.py" drag "$@"; }
size() { sed -i "s/^size=.*/size=${1/x/,}/" "$HOME/.config/kwinrulesrc"; busctl --user call org.kde.KWin /KWin org.kde.KWin reconfigure; sleep .4; }
probe() { quickshell ipc --pid $Q call qa "$@" 2>&1; }
start() {
    if [ -n "$ORIGINAL" ]; then MEDIA_FILE="${1:-}" AUDIO_FILE="${1:-}" DOCS_FILE="${1:-}" PACK_FILE="${1:-}" PACK_CREATE="" ARSENAL_DIR="${1:-$HOME}" quickshell -p "$ORIGINAL" >>"$OUT/app.log" 2>&1 & Q=$!
    else "$NAKAR_BIN" app "$APP" ${1:+"$1"} >>"$OUT/app.log" 2>&1 & Q=$!; fi
    for i in $(seq 60); do quickshell ipc --pid $Q show >/dev/null 2>&1 && return; kill -0 $Q 2>/dev/null || break; sleep .1; done; echo 'The application did not start'
}
: >"$OUT/app.log"
. $HOME/steps
X
sed 's/\x1b\[[0-9;]*m//g' "$out/app.log" | grep -E 'WARN|ERROR|caused' | sed -E 's/^ *//; s#/tmp/tmp\.[A-Za-z0-9]*##g' | sort | uniq -c | sort -rn | cut -c1-260 | head -30
