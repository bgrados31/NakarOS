#!/usr/bin/env bash
# Goes through a legacy desktop in a virtual KWin with a made-up home folder and captures it.
# Usage: captures.sh THEME ORIGINAL OUTPUT     ORIGINAL is the files/ folder of the theme's original repository (read only)
# STEPS: a file with other steps instead of the tour (see functions.steps). GST: GStreamer plug-ins, to record.
# TOOLS: folder with bin/ of helper programs. PY: python with OpenCV, only to measure the old version.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd); theme=$(realpath "$1"); F=$(realpath "$2"); mkdir -p "$3"; out=$(realpath "$3")
W=$(mktemp -d); trap 'rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"; mkdir -p "$W"/{.config/quickshell,.local/state,.local/share/valorant-ui/venv/bin,.cache,bin,wall}
cp -rL "$theme" "$W/theme"; ln -s "$W/theme" "$W/.config/quickshell/valorant"
[[ -d $F/.config/quickshell/valorant-store ]] && ln -s "$F/.config/quickshell/valorant-store" "$W/.config/quickshell/valorant-store"
ln -s "$F/.config/ryoku-valorant" "$W/.config/ryoku-valorant"; ln -s "$F/Pictures" "$W/Pictures"
for d in fonts icons; do ln -s "$F/.local/share/$d" "$W/.local/share/$d"; done
[[ -n ${PY:-} ]] && ln -s "$PY" "$W/.local/share/valorant-ui/venv/bin/python"
printf '#!/bin/sh\ncase "$*" in *-j*) echo "[]";; esac\n' >"$W/bin/hyprctl"; chmod +x "$W/bin/hyprctl"
cat >"$W/wall/shell.qml" <<Q
import QtQuick
import Quickshell
import Quickshell.Wayland
ShellRoot { PanelWindow { anchors { top: true; bottom: true; left: true; right: true } exclusionMode: ExclusionMode.Ignore; WlrLayershell.layer: WlrLayer.Background
 Image { anchors.fill: parent; source: "file://$F/Pictures/Wallpapers/valorant-agents.png"; fillMode: Image.PreserveAspectCrop } } }
Q
systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=170 -p TimeoutStopSec=5 env -u DISPLAY -u SESSION_MANAGER \
    -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$W/bin:${TOOLS:+$TOOLS/bin:}$PATH" HOME="$W" USER=lucia XDG_RUNTIME_DIR="$W/run" \
    XDG_CONFIG_HOME="$W/.config" XDG_STATE_HOME="$W/.local/state" XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-h LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 \
    QML2_IMPORT_PATH="$repo/compat:${NAKAR_QML:+$NAKAR_QML:}/run/current-system/sw/lib/qt-6/qml" \
    VALORANT_STORE_TRANSLATE=off NAKAR_BIN="${NAKAR_BIN:-nakar}" OUT="$out" REPO="$repo" STEPS="${STEPS:+$(realpath "$STEPS")}" GST="${GST:-}" LANG=es_CO.UTF-8 BASE="$repo/base" THEME="$W/theme" \
    dbus-run-session -- bash -u -s 2>"$out/bus.log" <<'X'
ulimit -c 0
if [ -n "$GST" ]; then
    unset PIPEWIRE_REMOTE; export PULSE_SERVER=unix:$XDG_RUNTIME_DIR/pulse/native GST_PLUGIN_SYSTEM_PATH_1_0=$GST
    pipewire >$OUT/pw.log 2>&1 & sleep .5; wireplumber -p policy >$OUT/wp.log 2>&1 & pipewire-pulse >$OUT/pulse.log 2>&1 & sleep 1
fi
kwin_wayland --virtual --width 1920 --height 1080 --socket $WAYLAND_DISPLAY >$OUT/kwin.log 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 60); do [ -S $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ] && break; sleep .1; done
[ -n "$STEPS" ] || quickshell -p $HOME/wall/shell.qml >/dev/null 2>&1 &
NAKAR_LEGACY=1 quickshell -p $BASE/shell.qml >$OUT/shell.log 2>&1 & Q=$!
for i in $(seq 60); do quickshell ipc --pid $Q call theme status >/dev/null 2>&1 && break; sleep .1; done
quickshell ipc --pid $Q call theme set $THEME
i() { quickshell ipc -p $THEME/shell.qml call "$@" 2>&1 | head -${L:-3}; }
f() { spectacle -b -n -f -o $OUT/$1.png >/dev/null 2>&1; }
sleep 7; quickshell ipc --pid $Q call theme status; f 01-lobby
ps -u $(id -u) -o args= | grep -E "[p]ython3?.*$HOME|[n]akar (vigia|servicio)" | sed "s#$HOME##; s#/nix/store/[^ ]*/##" | cut -c1-110
[ -n "$STEPS" ] && { . "$STEPS"; exit; }
i launcher toggle; sleep 3; f 02-launcher; i launcher toggle; sleep 1
i card set "$(ls $HOME/Pictures/tarjeta/* $HOME/Pictures/*/*.png 2>/dev/null | head -1)"
konsole --separate --nofork --title Uno -e sleep 160 >/dev/null 2>&1 & A=$!
kwrite >/dev/null 2>&1 & B=$!
sleep 4; i topbar calendar; sleep 2; f 03-calendar; i topbar calendar; sleep 1
i menu toggle; sleep 2; f 04-menu; i menu toggle; sleep 1
i netreport open; sleep 3.5; f 05-red; i netreport close; sleep 1
timeout 3 notify-send -a Prueba "Aviso de <b>prueba</b>" "Texto con <i>marcas</i> y acentos: ñ á"; sleep 1.5; f 06-notice; i toasts clear; i inbox list
i alerts test usb; sleep 1.5; f 07-usb
i clipboard toggle; sleep 1.5; f 08-clipboard; i clipboard toggle; sleep 1
i recorder toggle; sleep 1.5; f 09-recorder; i recorder toggle; sleep 1
i switcher next; sleep 1.5; f 10-alt-tab; i switcher commit; sleep .5
i dock minimize org.kde.kwrite; sleep 1.5; f 11-minimized; i dock activate org.kde.kwrite; sleep 1; f 12-restored
L=9 i kills status; i kills clear; kill -SEGV $B; sleep 1; kill -TERM $A; sleep 1.2; f 13-exits; L=9 i kills status; sleep .5
ls $HOME/.cache/valorant-ui 2>/dev/null; ls -l $HOME/.cache/valorant-ui/avatars 2>/dev/null | tail -n +2 | awk '{print $5,$9}'
X
sed 's/\x1b\[[0-9;]*m//g' "$out/shell.log" | grep -E 'WARN|ERROR|caused' | grep -vE 'absolute URLs' | sed -E 's/^ *//; s#/tmp/tmp\.[A-Za-z0-9]*##g' | sort | uniq -c | sort -rn | cut -c1-230 | head -45
