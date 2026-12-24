#!/usr/bin/env bash
# Python and wl-clipboard come from the same nixpkgs as the base.
# Build from the root with CARGO_TARGET_DIR=/tmp/nakar-target-service nix develop -c cargo build --manifest-path rust/Cargo.toml -p nakar-service --example probe-service
# To test the full program, set NAKAR=/path/to/binary.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")/../.."
deps=$(nix build --no-link --print-out-paths --impure --expr '
  let pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in [ (pkgs.python3.withPackages (p: [ p.dbus-next ])) pkgs.wl-clipboard ]')
while read -r dep; do export PATH="$dep/bin:$PATH"; done <<< "$deps"
work=$(mktemp -d); trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work/run"
systemd-run --user --wait --pipe --collect --quiet --working-directory="$PWD" -p RuntimeMaxSec=48 -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$PATH" \
    HOME="$work" XDG_RUNTIME_DIR="$work/run" XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" \
    XDG_CACHE_HOME="$work/cache" XDG_STATE_HOME="$work/state" \
    LANG="$NAKAR_LANGUAGE" LC_ALL="$NAKAR_LANGUAGE" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar LIBGL_ALWAYS_SOFTWARE=1 \
    NAKAR="${NAKAR:-/tmp/nakar-target-service/debug/examples/probe-service}" \
    dbus-run-session -- bash -eu -s <<'SESSION'
export DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS"
kwin_wayland --virtual --width 1400 --height 860 --socket "$WAYLAND_DISPLAY" >"$HOME/kwin.log" 2>&1 & kwin=$!
trap 'kill -KILL "$kwin" 2>/dev/null || true' EXIT
for i in {1..80}; do
    if [[ -S $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ]] && busctl --user introspect org.kde.KWin /org/kde/KWin/NightLight &>/dev/null; then break; fi
    sleep .1
done
test -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" || { cat "$HOME/kwin.log"; exit 1; }
dbus-monitor --session "type='method_call',interface='org.freedesktop.ScreenSaver'" >"$HOME/screen" 2>/dev/null &
python3 tests/service/test.py || { cat "$HOME/log"; tail "$HOME/kwin.log"; exit 1; }
SESSION
