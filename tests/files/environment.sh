set -euo pipefail
cd "$(dirname "$0")"
# the programs used by the tests, without installing anything
if [[ -z ${NAKAR_INSIDE:-} ]]; then
    exec nix shell --impure --expr 'with (builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.${builtins.currentSystem};
        [ (python3.withPackages (p: [ p.pygobject3 p.pillow ])) pdfium p7zip libarchive ffmpeg unzip glib.bin tinysparql dbus util-linux ]' -c env NAKAR_INSIDE=1 bash "./$(basename "$0")" "$@"
fi
# the first page of PDFs is rendered by our program using this library
export NAKAR_PDFIUM=${NAKAR_PDFIUM:-$(nix eval --impure --raw --expr '(builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.${builtins.currentSystem}.pdfium.outPath')/lib/libpdfium.so}
export NAKAR=${NAKAR_BIN:?path to the nakar program is missing}
export ARSENAL_OPS=${ARSENAL_OPS:-$(realpath ../../../Referencia/Ryoku-Valorant/files/.config/quickshell/valorant-arsenal/ops.py)}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data XDG_CACHE_HOME=$tmp/.cache XDG_STATE_HOME=$tmp/state XDG_RUNTIME_DIR=$tmp/run
unset NAKAR_KEY DBUS_SESSION_BUS_ADDRESS RECENT_XBEL DISPLAY WAYLAND_DISPLAY
mkdir -p "$tmp"/{config,data,.cache,state,run,share/applications}
chmod 700 "$tmp/run"
export QA_ROOT_FILE=/proc/version
test "$(id -u)" != 0 && test ! -w "$QA_ROOT_FILE" || exit 2
export XDG_DATA_DIRS="$tmp/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
printf '[Desktop Entry]\nType=Application\nName=Texto\nExec=%s %%f\nMimeType=text/plain;\n' "$(command -v cat)" >"$tmp/share/applications/texto.desktop"
printf '[MIME Cache]\ntext/plain=texto.desktop;\n' >"$tmp/share/applications/mimeinfo.cache"
mkdir -p "$tmp/bin"
export DBUS_PROBE=$(command -v dbus-run-session)
printf '<busconfig><type>session</type><listen>unix:tmpdir=%s</listen><standard_session_servicedirs/><policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>' "$tmp/run" >"$tmp/bus.conf"
printf '#!/bin/sh\nexec "$DBUS_PROBE" --config-file="$HOME/bus.conf" "$@"\n' >"$tmp/bin/dbus-run-session"
chmod +x "$tmp/bin/dbus-run-session"
export PATH="$tmp/bin:$PATH"
