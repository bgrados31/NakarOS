#!/usr/bin/env bash
# Tests the custom lock screen with `kscreenlocker_greet --testing` inside a virtual KWin.
# NEVER locks the real session.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$(mktemp -d)}; mkdir -p "$out"; out=$(realpath "$out")
mode=${MODE:-light}
W=$(mktemp -d); trap 'chmod -R u+w "$W"; rm -rf -- "$W"' EXIT
mkdir -m700 "$W/run"
mkdir -p "$W"/{.config/nakar,.cache,.local/state/nakar,.local/share/plasma/shells}
cp -r "$repo/lock/org.nakar.lock" "$W/.local/share/plasma/shells/org.nakar.lock"
mkdir -p "$W/.local/share/plasma/shells/org.nakar.lock/contents/lockscreen/fonts"
cp "$repo/themes/tide/fonts/Figtree-Regular.ttf" "$repo/themes/tide/fonts/Figtree-Bold.ttf" "$W/.local/share/plasma/shells/org.nakar.lock/contents/lockscreen/fonts/"
printf '%s' "$mode" >"$W/.local/state/nakar/mode-now"
printf '%s' "$repo/themes/tide" >"$W/.local/state/nakar/theme"
if [ "$mode" = "dark" ]; then
cat >"$W/.config/kscreenlockerrc" <<INI
[Greeter]
WallpaperPlugin=org.kde.image

[Greeter][Wallpaper][org.kde.image][General]
Image=file://$repo/themes/tide/wallpapers/abyss.jpg

[Greeter][LnF][General]
dark=true
font=Figtree
radius=22
surface=#000000
raised=#1c1c1f
text=#f4f4f5
muted=#a3a3aa
accent=#eceae4
onAccent=#0c0c0e
danger=#ff7a75
wallpaper=file://$repo/themes/tide/wallpapers/abyss.jpg
showNotices=true
INI
else
cat >"$W/.config/kscreenlockerrc" <<INI
[Greeter]
WallpaperPlugin=org.kde.image

[Greeter][Wallpaper][org.kde.image][General]
Image=file://$repo/themes/tide/wallpapers/lagoon.jpg

[Greeter][LnF][General]
dark=false
font=Figtree
radius=22
surface=#eef8f5
raised=#ffffff
text=#07262f
muted=#41626b
accent=#ff6b4a
onAccent=#2b0a02
danger=#c02a2a
wallpaper=file://$repo/themes/tide/wallpapers/lagoon.jpg
showNotices=true
INI
fi

printf '%s\n' ${STYLE:-} >>"$W/.config/kscreenlockerrc"    # STYLE="clockPlace=left veil=0.2": how the person wants it
GREET=$(command -v kscreenlocker_greet 2>/dev/null || echo /run/current-system/sw/libexec/kscreenlocker_greet)
[ -x "$GREET" ] || { echo "✘ kscreenlocker_greet not found"; exit 1; }

systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=40 -p TimeoutStopSec=3 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY \
    PATH="$PATH" HOME="$W" XDG_RUNTIME_DIR="$W/run" XDG_CONFIG_HOME="$W/.config" \
    XDG_DATA_HOME="$W/.local/share" XDG_CACHE_HOME="$W/.cache" XDG_STATE_HOME="$W/.local/state" \
    XDG_DATA_DIRS="$W/.local/share:/run/current-system/sw/share" \
    DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent \
    PLASMA_DEFAULT_SHELL=org.nakar.lock QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar-lock LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 \
    LANG="$NAKAR_LANGUAGE" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" QT_PLUGIN_PATH="$NAKAR_QT_PLUGINS" \
    QML2_IMPORT_PATH="${NAKAR_LANGUAGE_QT:+$NAKAR_LANGUAGE_QT/lib/qt-6/qml:}/run/current-system/sw/lib/qt-6/qml" \
    OUT="$out" GREET="$GREET" MODE="$mode" \
    dbus-run-session -- bash -u -s 2>"$out/bus.log" <<'X'
kwin_wayland --virtual --width 1400 --height 860 --socket "$WAYLAND_DISPLAY" >"$OUT/kwin.log" 2>&1 & K=$!
trap 'kill -9 $K 2>/dev/null' EXIT
for i in $(seq 80); do [ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ] && break; sleep .1; done
sleep .4
QT_FORCE_STDERR_LOGGING=1 "$GREET" --testing --shell org.nakar.lock >"$OUT/greet.log" 2>&1 & G=$!
sleep 3.0
if kill -0 "$G" 2>/dev/null; then
    echo "✔ kscreenlocker_greet --testing started org.nakar.lock ($MODE)"
else
    echo "✘ kscreenlocker_greet exited early"
    cat "$OUT/greet.log"
    exit 1
fi
spectacle -b -n -f -o "$OUT/lock-$MODE.png" >/dev/null 2>&1
test -s "$OUT/lock-$MODE.png" && echo "✔ captura bloqueo-$MODE.png generada" || { echo "✘ no screenshot"; exit 1; }
kill "$G" 2>/dev/null || true
wait "$G" 2>/dev/null || true
if grep -E 'Failed to load lockscreen QML|TypeError|ReferenceError|is not a type|Unable to assign|Cannot assign' "$OUT/greet.log"; then
    echo "✘ QML errors in lock screen"
    exit 1
fi
echo "✔ lock screen without QML errors"
X
