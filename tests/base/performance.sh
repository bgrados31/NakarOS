#!/usr/bin/env bash
# Reproducible desktop benchmark: PSS/RSS and idle CPU (6 s) and opening latency of panels/start.
# THEME=folder measures another theme, SIZE=1920x1080 another screen.
# SESSION_ENV="NAME=value …" reaches KWin too: with it the graphics card can be chosen.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd)
W=$(mktemp -d); trap 'chmod -R u+w "$W"; rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"; mkdir -p "$W"/{.config,.cache,.local/state/nakar,bin}
ln -s "$(command -v "${NAKAR_BIN:-/tmp/nakar-desktop/debug/nakar}")" "$W/bin/nakar"
data=$W/.data; mkdir "$data"; cp -r "$repo"/{base,components,themes,apps} "$data/"
cp "$repo/tests/base/rehearsal/System.qml" "$data/base/System.qml"
[[ -z ${THEME:-} ]] || printf %s "$(realpath "$THEME")" >"$W/.local/state/nakar/theme"; size=${SIZE:-1400x860}

systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=45 -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$W/bin:$PATH" HOME="$W" \
    XDG_RUNTIME_DIR="$W/run" XDG_CONFIG_HOME="$W/.config" XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" XDG_STATE_HOME="$W/.local/state" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-perf ${SESSION_ENV:-} \
    NAKAR_LEVEL=complete WIDTH="${size%x*}" HEIGHT="${size#*x}" NAKAR_DATA="$data" QML2_IMPORT_PATH="$data/components:/run/current-system/sw/lib/qt-6/qml" \
    dbus-run-session -- bash -u -s 2>/dev/null <<'X'
kwin_wayland --virtual --width $WIDTH --height $HEIGHT --socket "$WAYLAND_DISPLAY" >/dev/null 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 80); do [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && break; sleep .1; done
nakar desktop >/dev/null 2>&1 & Q=$!       # `exec`s quickshell: same process
for i in $(seq 80); do quickshell ipc --pid "$Q" call theme status 2>/dev/null | grep -q '"name"' && break; sleep .1; done
sleep 14     # the greeting ends

read_cpu() { awk '{print $14+$15}' "/proc/$1/stat"; }
read_mem_kb() { awk '/^Pss:/{p=$2} /^Rss:/{r=$2} END{printf "%d %d\n", p+0, r+0}' "/proc/$1/smaps_rollup"; }

C1=$(read_cpu "$Q")
sleep 6
C2=$(read_cpu "$Q")
CLK=$(getconf CLK_TCK)
CPU_PCT=$(awk -v d=$((C2-C1)) -v c="$CLK" 'BEGIN{printf "%.2f", (d / c) / 6.0 * 100.0}')
read -r PSS_IDLE RSS_IDLE <<<"$(read_mem_kb "$Q")"

ms() { date +%s%3N; }
T0=$(ms); quickshell ipc --pid "$Q" call launcher toggle >/dev/null; T1=$(ms); LAT_START=$((T1 - T0))
quickshell ipc --pid "$Q" call launcher toggle >/dev/null
T0=$(ms); quickshell ipc --pid "$Q" call panel open control >/dev/null; T1=$(ms); LAT_CONTROL=$((T1 - T0))
quickshell ipc --pid "$Q" call panel open control >/dev/null
T0=$(ms); quickshell ipc --pid "$Q" call overview toggle >/dev/null; T1=$(ms); LAT_OVERVIEW=$((T1 - T0))
quickshell ipc --pid "$Q" call overview toggle >/dev/null
read -r PSS_AFTER RSS_AFTER <<<"$(read_mem_kb "$Q")"

CARDS=$(ls -l "/proc/$Q/fd" | grep -oE "/dev/(nvidia[0-9]+|dri/renderD[0-9]+)" | sort -u | tr "\n" " " || true)
echo "CARDS=${CARDS:-none, the processor draws}"
echo "IDLE_CPU_PCT=$CPU_PCT"
echo "IDLE_PSS_MIB=$(awk -v k="$PSS_IDLE" 'BEGIN{printf "%.1f", k/1024}')"
echo "IDLE_RSS_MIB=$(awk -v k="$RSS_IDLE" 'BEGIN{printf "%.1f", k/1024}')"
echo "PSS_AFTER_PANELS_MIB=$(awk -v k="$PSS_AFTER" 'BEGIN{printf "%.1f", k/1024}')"
echo "LATENCY_START_MS=$LAT_START"
echo "LATENCY_CONTROL_MS=$LAT_CONTROL"
echo "LATENCY_OVERVIEW_MS=$LAT_OVERVIEW"
kill "$Q" 2>/dev/null || true; wait "$Q" 2>/dev/null || true
X
