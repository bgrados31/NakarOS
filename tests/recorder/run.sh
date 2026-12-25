#!/usr/bin/env bash
# Compresses with the processor. ENCODER=va|va-low-power|nvidia tries the graphics card of this machine.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work/run" "$work/config"
nakar=${NAKAR_BIN:?path to the nakar program is missing}
plugins=$(nix eval --impure --raw --expr '
  let p = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in with p.gst_all_1; p.lib.makeSearchPath "lib/gstreamer-1.0"
    [ gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly p.pipewire ]')
support=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
systemd-run --user --wait --pipe --collect --quiet --working-directory="$PWD" \
    -p RuntimeMaxSec=70 -p TimeoutStopSec=3 env -i LANG="$LANG" LC_ALL="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" PATH="$support:$PATH" \
    HOME="$work" XDG_RUNTIME_DIR="$work/run" XDG_CONFIG_HOME="$work/config" \
    XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache" XDG_STATE_HOME="$work/state" \
    PIPEWIRE_RUNTIME_DIR="$work/run" PULSE_SERVER="unix:$work/run/pulse/native" \
    GST_PLUGIN_SYSTEM_PATH_1_0="$plugins" LIBGL_ALWAYS_SOFTWARE=1 NAKAR_ENCODER="${ENCODER:-software}" WAYLAND_DISPLAY=nakar \
    QT_QPA_PLATFORM=wayland QML2_IMPORT_PATH=/run/current-system/sw/lib/qt-6/qml \
    dbus-run-session -- bash -eu -s -- "$nakar" "${1:-}" "${2:-}" <<'SESSION'
trap 'tail -n 12 "$HOME"/*.log' ERR
wait_until() { for ((i=0;i<80;i++)); do "$@" >/dev/null 2>&1 && return 0; sleep .1; done; return 1; }
echo 'XDG_VIDEOS_DIR="$HOME/Mis vídeos"' >"$XDG_CONFIG_HOME/user-dirs.dirs"
pipewire >"$HOME/pw.log" 2>&1 &
wait_until test -S "$XDG_RUNTIME_DIR/pipewire-0"
# Link policy only, without discovering physical devices.
wireplumber -p policy >"$HOME/wp.log" 2>&1 &
pipewire-pulse >"$HOME/pulse.log" 2>&1 &
wait_until pactl info
pactl load-module module-null-sink sink_name=probe
pactl load-module module-null-sink sink_name=voice
pactl load-module module-remap-source master=voice.monitor source_name=mic
pactl set-default-sink probe
pactl set-default-source mic
kwin_wayland --virtual --width 1200 --height 900 --socket nakar >"$HOME/kwin.log" 2>&1 &
wait_until test -S "$XDG_RUNTIME_DIR/nakar"
kscreen-doctor output.Virtual-0.scale.1.5
kscreen-doctor -o | grep -E "Geometry|Scale"
quickshell -p "$PWD/tests/recorder/background.qml" >"$HOME/qs.log" 2>&1 &
sleep 1
python3 -u tests/recorder/tests.py "$1" "$2" "$3"
SESSION
