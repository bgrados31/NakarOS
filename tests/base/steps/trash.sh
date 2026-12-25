# The trash for themes (nakar.trash) and minimizing a window that is not the one in use.
mkdir -p "$HOME/bins" "$HOME/.local/share/Trash/info"; T="$HOME/.local/share/Trash/files"
cat >"$HOME/bins/Bar.qml" <<'Q'
import QtQuick
Rectangle {
    id: root
    required property var nakar
    property int thrown: 0
    property int emptied: 0
    Connections { target: root.nakar.trash; function onThrown() { root.thrown++ } function onEmptied() { root.emptied++ } }
    onThrownChanged: console.warn("PROBE thrown", thrown); onEmptiedChanged: console.warn("PROBE emptied", emptied)
    readonly property int count: nakar.trash.count
    onCountChanged: console.warn("PROBE count", count)
    Row {
        Rectangle { width: 100; height: 40; color: "red"; MouseArea { anchors.fill: parent; onClicked: root.nakar.trash.open() } }
        Rectangle { width: 100; height: 40; color: "blue"; MouseArea { anchors.fill: parent; onClicked: root.nakar.trash.empty() } }
        Rectangle { width: 100; height: 40; color: "green"; MouseArea { anchors.fill: parent; onClicked: root.nakar.windows.minimize(0) } }
    }
}
Q
echo '{"api":1,"name":"Bins","layout":{"bar":{"edge":"top","size":40}},"views":{"bar":"Bar.qml"}}' >"$HOME/bins/theme.json"
ipc theme set "$HOME/bins" >/dev/null; check "a theme with a trash loads" '"name":"Bins","error":"","fallen":\[\]' ipc theme status; sleep 1
said() { grep -o "PROBE $1 [0-9]*" "$OUT/shell.log" | tail -1; }
# as Files leaves them: this home is in /tmp, where nothing can be thrown away
for n in one.txt .two; do echo x >"$T/$n"; printf '[Trash Info]\nPath=%s\nDeletionDate=2026-01-01T10:00:00\n' "$HOME/$n" >"$T/../info/$n.trashinfo"; done
check "it counts what is thrown away, hidden files too" 'count 2' said count; check "and tells" 'thrown 2' said thrown
click 50 20; check "opens in Files" '"app":"org.nakar.files"' ipc windows list; check "at the trash" '\(Trash · Files\|Papelera · \)' ipc windows list; sleep 1
kwrite >/dev/null 2>&1 & check "with another window in front" '"app":"org.kde.kwrite"' ipc windows list; sleep .5
click 250 20; check "the one behind can be minimized" '"app":"org.nakar.files".*"minimized":true' ipc windows list; sleep .4
click 250 20; sleep .5; check "and asking again does not bring it back" '"app":"org.nakar.files".*"minimized":true' ipc windows list
click 150 20; check "emptying it leaves nothing" 'count 0' said count; check "and tells" 'emptied 1' said emptied
[ -z "$(ls -A "$T")" ] && ok "in the disk either" || ko "something is left" "$(ls -A "$T")"
