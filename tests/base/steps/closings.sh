# What a theme hears when a window closes: which one, whether it could be seen, and whether its program fell.
mkdir -p "$HOME/some"
cat >"$HOME/some/Panels.qml" <<'Q'
import QtQuick
Item {
    id: root
    required property var nakar
    Component.onCompleted: nakar.closings.watch(root, true)
    Component.onDestruction: nakar.closings.watch(root, false)
    Connections { target: root.nakar.closings; function onClosed(w) { console.info("CLOSED", w.app, w.crashed ? "fell" : "closed", w.hidden ? "hidden" : "seen", w.screen !== "", "[" + w.ahead.join(" ") + "]") } }
}
Q
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["control"],"panels":false}' >"$HOME/some/theme.json"
said() { grep -oE 'CLOSED .*' "$OUT/shell.log" | tail -1; }; told() { grep -c 'CLOSED ' "$OUT/shell.log"; }; same() { [[ $2 == "$3" ]] && ok "$1" || ko "$1" "$2, not $3"; }; engine() { pgrep -P "$Q" -f 'watcher exits' | wc -l; }
place() { ipc windows list | jq -r --arg a "$1" 'map(.app | startswith($a)) | index(true)'; }
same "nobody watches: no engine" "$(engine)" 0
ipc theme set "$HOME/some" >/dev/null; sleep .6; same "a theme that watches starts it" "$(engine)" 1
kwrite >/dev/null 2>&1 & check "a window opens" kwrite ipc windows list; sleep .6
konsole --separate --nofork -e sleep 55 >/dev/null 2>&1 & K=$!; check "and another over it" konsole ipc windows list; sleep 1.2
ipc windows close "$(place org.kde.kwrite)"; check "one closes, with the one used after it" 'CLOSED org.kde.kwrite closed seen true \[org.kde.konsole\]' said
kill -SEGV $K; check "a program that falls" 'CLOSED org.kde.konsole fell seen true \[\]' said
kwrite >/dev/null 2>&1 & check "again a window" kwrite ipc windows list; sleep .8; ipc windows toggle 0; sleep .6; ipc windows close 0; check "minimized, nobody saw it" 'CLOSED org.kde.kwrite closed hidden' said
echo uno >"$HOME/a.txt"; n=$(told); kwrite "$HOME/a.txt" >/dev/null 2>&1 & check "and one with something written" a.txt ipc windows list; sleep 1; key 35; key 24; sleep .3; ipc windows close 0; sleep 1; photo dialog; key 1; sleep .8; same "its dialog is not a window that closes" "$(told)" "$n"
ipc theme set tide >/dev/null; sleep .6; same "without the theme, the engine leaves" "$(engine)" 0
