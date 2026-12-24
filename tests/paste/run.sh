#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work/run" "$work/config"
echo -e '[Layout]\nUse=true\nLayoutList=latam,es,us' >"$work/config/kxkbrc"
support=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
extras=$(nix eval --impure --raw --expr '
  let p = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in p.lib.makeBinPath [ p.wl-clipboard ]')
systemd-run --user --wait --pipe --collect --quiet --working-directory="$PWD" \
    -p RuntimeMaxSec=45 -p TimeoutStopSec=3 env -i LANG="$LANG" LC_ALL="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" PATH="$extras:$support:$PATH" \
    HOME="$work" XDG_RUNTIME_DIR="$work/run" XDG_CONFIG_HOME="$work/config" \
    XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache" XDG_STATE_HOME="$work/state" \
    LIBGL_ALWAYS_SOFTWARE=1 WAYLAND_DISPLAY=nakar QT_QPA_PLATFORM=wayland \
    QML2_IMPORT_PATH=/run/current-system/sw/lib/qt-6/qml \
    dbus-run-session -- bash -eu -s -- "${NAKAR_BIN:?path to the nakar program is missing}" <<'SESSION'
trap 'tail -n 30 "$HOME"/*.log' ERR
kwin_wayland --virtual --width 1000 --height 700 --socket nakar >"$HOME/kwin.log" 2>&1 &
for ((i=0;i<80;i++)); do [[ -S "$XDG_RUNTIME_DIR/nakar" ]] && break; sleep .05; done
python3 -u tests/paste/tests.py "$1"
SESSION
