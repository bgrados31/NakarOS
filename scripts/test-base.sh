#!/usr/bin/env bash
# Tests the Quickshell base in a virtual KWin without touching the user's session.
# Usage: scripts/test-base.sh [theme-folder] [output-folder]
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../tests/language.sh"; screens
cd "$(dirname "$0")/.."
work=$(mktemp -d); trap 'rm -rf -- "$work"' EXIT
mkdir -m700 "$work/run"
shots=${2:-$work/shots}; mkdir -p "$shots"
systemd-run --user --wait --pipe --collect --quiet --working-directory="$PWD" -p RuntimeMaxSec=60 -p TimeoutStopSec=5 \
    env -u DISPLAY -u SESSION_MANAGER -u DBUS_SESSION_BUS_ADDRESS -u XAUTHORITY PATH="$PATH" \
    HOME="$work" XDG_RUNTIME_DIR="$work/run" XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" \
    XDG_CACHE_HOME="$work/cache" XDG_STATE_HOME="$work/state" \
    QT_QPA_PLATFORM=wayland WAYLAND_DISPLAY=nakar LIBGL_ALWAYS_SOFTWARE=1 LANG="$LANG" NAKAR_LANGUAGES="$NAKAR_LANGUAGES" \
    QT_QPA_GENERIC_PLUGINS=nakarlanguage QT_PLUGIN_PATH="$NAKAR_QT_PLUGINS" \
    QML2_IMPORT_PATH="$PWD/components:${NAKAR_QML:-/run/current-system/sw/lib/qt-6/qml}" SHELL_CMD="${NAKAR_BASE:-quickshell -p $PWD/base/shell.qml}" \
    dbus-run-session -- bash -u -s -- "${1:-}" "$shots" 2>"$work/bus.log" <<'SESSION'
theme=$1 shots=$2 fails=0
kwin_wayland --virtual --width 1400 --height 860 --socket "$WAYLAND_DISPLAY" >"$HOME/kwin.log" 2>&1 & kwin=$!
trap 'kill -KILL $kwin 2>/dev/null' EXIT
until_ok() { for ((i=0; i<60; i++)); do "$@" >/dev/null 2>&1 && return 0; sleep .1; done; return 1; }
until_ok test -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY"
$SHELL_CMD >"$HOME/shell.log" 2>&1 & shell=$!
ipc() { quickshell ipc --pid "$shell" call "$@"; }
says() { local want=$1; shift; [[ $(ipc "$@" 2>/dev/null) == *"$want"* ]]; }
check() { local label=$1; shift; if until_ok "$@"; then echo "✔ $label"; else echo "✘ $label"; fails=$((fails+1)); fi; }
shot() { sleep .7; spectacle -b -n -f -o "$shots/$1.png" >/dev/null 2>&1; }
two() { [[ $(ipc windows list | grep -o '"app"' | wc -l) == 2 ]]; }
active() { ipc windows list | jq -e ".[$1].active == $2 and .[$1].minimized == $3"; }

check "starts with Tide, the default theme" says '"name":"Tide","error":"","fallen":[]' theme status
shot tide; ipc panel toggle; check "opens the control center" says '"open":true' panel status; shot tide-panel; ipc panel toggle
ipc launcher toggle; shot tide-finder; ipc launcher toggle
check "Tide loads completely, including the finder" says '"name":"Tide","error":"","fallen":[]' theme status
ipc theme reset; check "returns to neutral look" says '"name":"Neutro","error":""' theme status
konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 &
konsole --separate --nofork -e sleep 50 >/dev/null 2>&1 &
check "sees both windows" two
ipc windows toggle 0; check "brings a window to front" active 0 true false
ipc windows toggle 0; check "minimizes the active one" active 0 false true
ipc windows toggle 0; check "restores it" active 0 true false
shot neutral
ipc launcher toggle; check "opens the launcher" says open launcher status
check "finds Konsole" says Konsole launcher search kons
shot launcher; ipc launcher toggle
if [[ -n $theme ]]; then
    ipc theme set "$theme"; check "applies the theme" says '"error":"","fallen":[]' theme status
    [[ $(ipc theme status) != *Neutro* ]] && echo "  $(ipc theme status)"
    check "keeps windows when switching" two
    shot theme; ipc launcher toggle; shot theme-launcher; ipc launcher toggle
fi
ipc theme set "$PWD/tests/base/broken"; check "a broken view falls back to neutral and the rest continues" says '"name":"Roto","error":"","fallen":["dock"]' theme status
ipc windows toggle 1; check "windows respond with the broken theme" active 1 true false
shot broken
broken_widget() { ipc widgets status | jq -e 'any(.list[]; .use == "theme:mix/Bad" and .up == false)'; }
ipc theme set "$PWD/tests/base/mix"; check "a broken widget does not affect the others" says '"name":"Mezcla","error":"","fallen":[]' theme status; check "and it knows which one is broken" broken_widget
ipc theme set "$PWD/tests/base/crash"; check "if the theme desktop crashes, neutral returns" says '"fallen":["entry"]' theme status
shot fallen
fresh() { scripts/nakar-theme new example "Tema de ejemplo" && scripts/nakar-theme list | grep -q "Tema de ejemplo"; }
check "creates a theme from the template" fresh
ipc theme set "$XDG_DATA_HOME/nakar/themes/example"; check "the template loads without errors" says '"name":"Tema de ejemplo","error":"","fallen":[]' theme status
shot template
mkdir -p "$XDG_DATA_HOME/nakar/widgets"; cp -r tests/base/Counter "$XDG_DATA_HOME/nakar/widgets/"
for t in one two; do scripts/nakar-theme new $t >/dev/null; f=$XDG_DATA_HOME/nakar/themes/$t/theme.json; jq --arg n $t '.name=$n | .widgets=[{use:"common:Counter",width:200,height:60}]' $f >$f.n && mv $f.n $f; done
for t in one two; do scripts/nakar-theme use $t >/dev/null; check "the manager activates '$t' with the common widget" says "\"name\":\"$t\",\"error\":\"\",\"fallen\":[]" theme status; done
ipc theme set /no/exists; check "a missing theme falls back to the factory one" says '"name":"Tide","error":""' theme status
mkdir "$HOME/v9"; echo '{"api":9}' >"$HOME/v9/theme.json"
ipc theme set "$HOME/v9"; check "rejects a future contract" says 'contrato 9' theme status
ipc theme reset; check "resets" says '"name":"Neutro","error":""' theme status
ipc windows close 0; one() { [[ $(ipc windows list | grep -o '"app"' | wc -l) == 1 ]]; }; check "closes a window" one
grep -E 'WARN|ERROR' "$HOME/shell.log" | grep -vE 'Tema:|broken|Bad|NotFound|Fontconfig' | sort | uniq -c | head -15
[[ $fails == 0 ]] || tail -25 "$HOME/shell.log"
exit $fails
SESSION
