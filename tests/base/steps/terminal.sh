# Super+X: the person's terminal, or the small one of a theme that draws it.
now() { ipc panel typed; }
key 125+45; check "Super+X opens the terminal" konsole ipc windows list; no "and no panel" '"panel":"terminal"'
mkdir -p "$HOME/some"
echo 'import QtQuick; Item { id: r; required property var nakar; Connections { target: r.nakar.terminal; function onEnded(c) { console.info("ENDED", c) } } }' >"$HOME/some/Panels.qml"
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["terminal"],"panels":false}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; sleep .4
key 125+45; check "with a theme that draws it, its panel" '"panel":"terminal"'
ipc panel type 'mkdir -p cosas && cd cosas && echo hecho; exit 3'; check "it runs there and remembers the folder" '"folder":"~/cosas","lines":\["asked mkdir[^,]*","said hecho","wrong' now
ended() { grep -o 'ENDED.*' "$OUT/shell.log" | tail -1; }; check "and the theme hears how it ended" 'ENDED 3' ended
ipc panel type exit; check "exit closes it" '"panel":""'
