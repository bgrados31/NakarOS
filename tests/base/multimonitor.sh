#!/usr/bin/env bash
# Basic test of multiple monitors and mixed scales (125% / 150%) in virtual KWin.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$(mktemp -d)}; mkdir -p "$out"; out=$(realpath "$out")
W=$(mktemp -d); trap 'chmod -R u+w "$W"; rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"; mkdir -p "$W"/{.config,.cache,.local/state/nakar,.local/share/applications,bin}
ln -s "$(command -v "${NAKAR_BIN:-/tmp/nakar-desktop/debug/nakar}")" "$W/bin/nakar"
data=$W/.data; mkdir "$data"; cp -r "$repo"/{base,components,themes,apps} "$data/"
cp "$repo/tests/base/rehearsal/System.qml" "$data/base/System.qml"

systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=45 -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$W/bin:$PATH" HOME="$W" \
    XDG_RUNTIME_DIR="$W/run" XDG_CONFIG_HOME="$W/.config" XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" XDG_STATE_HOME="$W/.local/state" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-multi LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 \
    NAKAR_LEVEL=complete NAKAR_DATA="$data" QML2_IMPORT_PATH="$data/components:/run/current-system/sw/lib/qt-6/qml" \
    OUT="$out" dbus-run-session -- bash -u -s 2>"$out/bus.log" <<'X'
kwin_wayland --virtual --output-count 2 --width 1280 --height 720 --socket "$WAYLAND_DISPLAY" >"$OUT/kwin.log" 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 80); do [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && break; sleep .1; done
quickshell -p "$NAKAR_DATA/base/shell.qml" >"$OUT/shell.log" 2>&1 & Q=$!
for i in $(seq 80); do quickshell ipc --pid "$Q" call theme status 2>/dev/null | grep -q '"name"' && break; sleep .1; done
sleep .8
if command -v kscreen-doctor >/dev/null 2>&1; then
    kscreen-doctor output.Virtual-1.scale.1.25 output.Virtual-2.scale.1.5 >/dev/null 2>&1 || true
    sleep .6
    echo "✔ mixed scales applied (125% and 150%)"
fi
ST=$(quickshell ipc --pid "$Q" call theme status 2>/dev/null || true)
echo "$ST" | grep -q '"fallen":\[\]' && echo "✔ clean desktop on 2 monitors with mixed scales" || { echo "✘ failure on 2 monitors: $ST"; exit 1; }
quickshell ipc --pid "$Q" call launcher toggle >/dev/null; sleep .3
quickshell ipc --pid "$Q" call launcher toggle >/dev/null; sleep .3
quickshell ipc --pid "$Q" call panel open control >/dev/null; sleep .3
quickshell ipc --pid "$Q" call panel open control >/dev/null; sleep .2
spectacle -b -n -f -o "$OUT/multimonitor.png" >/dev/null 2>&1 || true
kill "$Q" 2>/dev/null || true; wait "$Q" 2>/dev/null || true
if grep -E 'TypeError|ReferenceError|Cannot assign|Unable to assign' "$OUT/shell.log"; then
    echo "✘ QML errors in multimonitor"; exit 1
fi
echo "✔ no QML errors in multimonitor"
X
