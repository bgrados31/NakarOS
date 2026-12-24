#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work"/{run,config,data,cache}
pkgs=$(nix eval --raw --impure --expr '(builtins.getFlake (toString ./.)).inputs.nixpkgs.outPath')
support=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
nix shell "$pkgs"#{exiv2,libjpeg_turbo,imagemagick,glib} -c bash -c '
    exec env -i LANG="$LANG" LC_ALL="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" HOME="$1" XDG_RUNTIME_DIR="$1/run" \
    XDG_CONFIG_HOME="$1/config" XDG_DATA_HOME="$1/data" XDG_CACHE_HOME="$1/cache" \
    PATH="$2:$PATH:/run/current-system/sw/bin" bash -eu -c '\''timeout 55 python3 -u tests/media/tests.py "$1" && timeout 55 python3 -u tests/media/test_fresh.py "$1"'\'' bash "$3"
' bash "$work" "$support" "${NAKAR_BIN:?path to the nakar program is missing}"
nix shell "$pkgs"#satty -c bash -c '
    exec systemd-run --user --wait --pipe --quiet --collect --working-directory="$PWD" \
        -p RuntimeMaxSec=15 -p TimeoutStopSec=2 env -i LANG="$LANG" LC_ALL="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" HOME="$1" \
        XDG_RUNTIME_DIR="$1/run" XDG_DATA_HOME="$1/data" XDG_CONFIG_HOME="$1/config" \
        XDG_CACHE_HOME="$1/cache" WAYLAND_DISPLAY=media GTK_A11Y=none GDK_BACKEND=wayland \
        LIBGL_ALWAYS_SOFTWARE=1 PATH="$2:$PATH" dbus-run-session -- bash -eu -s -- "$3"
' bash "$work" "$support" "${NAKAR_BIN:?path to the nakar program is missing}" 2>"$work/satty.log" <<'SESSION' || { cat "$work/satty.log" >&2; exit 1; }
kwin_wayland --virtual --width 1000 --height 700 --socket media >"$HOME/kwin.log" 2>&1 &
for ((i=0;i<80;i++)); do [[ -S "$XDG_RUNTIME_DIR/media" ]] && break; sleep .05; done
python3 tests/media/satty.py "$1"
SESSION
