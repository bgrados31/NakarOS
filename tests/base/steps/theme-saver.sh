# What a theme draws while nobody is there.
now() { ipc saver status; }
mkdir -p "$HOME/some"; echo '{"api":1,"name":"Some","saver":"Saver.qml"}' >"$HOME/some/theme.json"
echo 'import QtQuick; Rectangle { required property var nakar; required property bool main; color: "#204060"; Component.onCompleted: console.info("SAVER", main) }' >"$HOME/some/Saver.qml"
ipc saver start; check "without a theme that has it, nothing" '"present":false.*"showing":false' now
ipc theme set "$HOME/some" >/dev/null; check "the theme brings it" '"present":true,"on":true,"always":false,"wait":120' now
check "and it waits for «stay awake»" '"listening":false' now
ipc saver start; check "it can be seen at once" '"showing":true,"trying":true' now; sleep .3; photo saver; check "drawn by the theme" 'SAVER true' cat "$OUT/shell.log"
key 30; check "any key takes it away" '"showing":false' now
ipc saver set '{"always":true,"wait":30}'; check "always, if the person wants" '"always":true,"wait":30.*"listening":true' now
ipc saver set '{"on":false}'; check "or never" '"listening":false' now; check "and it is kept" '"on":false' cat "$HOME/.config/nakar/saver.json"
echo 'import QtQuick; Nothing {}' >"$HOME/some/Saver.qml"; ipc theme set "$HOME/some" >/dev/null; sleep .5; ipc saver start; sleep .3; check "one that cannot be drawn does not stay" '"present":false.*"showing":false' now
echo 'import QtQuick; Rectangle { required property var nakar; required property bool main }' >"$HOME/some/Saver.qml"
echo '{"api":1,"name":"Some","saver":"Saver.qml","saverChoices":[{"id":"maps","name":"Maps","picture":"maps.jpg"},{"id":"films","name":"Films"}]}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null
saver() { nakar desktop saver "$@" 2>&1; }
check "what the theme can show, from any app" '"choices":\[{"id":"maps","name":"Maps","about":"","picture":"file://.*/some/maps.jpg"},{"id":"films".*"choice":"maps"' saver
check "another is chosen" '"choice":"films"' saver choose films; check "and the theme keeps it" '"show":"films"' cat "$HOME/.local/state/nakar/themes/some.json"
no "one it does not have is refused" '"choice"' saver choose other; check "what is set arrives" '"on":true,"always":false,"wait":300' saver set '{"on":true,"always":false,"wait":300}'
check "and it can be seen" '"showing":true' saver try; key 30
echo '{"api":1,"name":"Some","saver":"Saver.qml","saverChoices":[{"id":"../x","name":"X"}]}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; check "a choice out of the theme is refused" '"error":"[^"]' ipc theme status
