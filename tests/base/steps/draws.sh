# A theme that draws some panels itself, in its view `panels`, and leaves the others to the base.
mkdir -p "$HOME/some"
cat >"$HOME/some/Panels.qml" <<'Q'
import QtQuick
import Quickshell
import Quickshell.Wayland
Item {
    id: root
    required property var nakar
    readonly property string mine: nakar.theme.draws.includes(nakar.panel) ? nakar.panel : ""
    PanelWindow { visible: root.mine !== ""; implicitWidth: 300; implicitHeight: 200; WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive; Rectangle { anchors.fill: parent; color: "#2060ff" } Shortcut { sequence: "Escape"; onActivated: root.nakar.panel = "" } }
    onMineChanged: console.info("MINE", mine, nakar.panelPage)
    readonly property int popping: nakar.notices.fresh.length
    onPoppingChanged: console.info("POPPING", popping)
}
Q
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["control","notices"],"panels":false}' >"$HOME/some/theme.json"
said() { grep -oE '(MINE|POPPING).*' "$OUT/shell.log" | tail -1; }
ipc theme set "$HOME/some" >/dev/null; check "it loads" '"name":"Some","error":""' ipc theme status
ipc panel page control wifi; check "its view hears of its panel and the page" 'MINE control wifi' said; sleep .5; photo own
key 1; check "Escape reaches it" '"panel":""'
ipc panel open today; sleep .8; photo base; check "the base draws the one it did not take" '"panel":"today"'; check "and its view knows nothing of it" 'MINE  ' said; key 1; check "and closes it" '"panel":""'
notifies Correo '' 'Ha llegado algo' 'Un texto corto'; check "the notification is for it" 'POPPING 1' said; ipc notices clear
echo 'import QtQuick; Item { broken' >"$HOME/some/Panels.qml"; ipc theme set "$HOME/some" >/dev/null; sleep .5; ipc panel open control; sleep .8; photo fallen
check "if its view fails, the base draws them all" '"fallen":\["panels"\]' ipc theme status; key 1
echo '{"api":1,"name":"Some","draws":["control"]}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; check "«draws» needs the view" 'draws' ipc theme status
# «shots»: the countdown and the thumbnail of a screenshot are the theme's
cat >"$HOME/some/Panels.qml" <<'Q'
import QtQuick
Item {
    required property var nakar
    readonly property string shot: nakar.captureApi.countdown > 0 ? "in " + nakar.captureApi.countdown : nakar.captureApi.toast?.kind ?? ""
    onShotChanged: console.info("MINE", shot)
}
Q
echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["shots"],"panels":false}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; sleep .4
ipc capture delay 3; ipc capture start screen; check "a theme can draw the countdown" 'MINE in 3' said; sleep .4; photo shots; ipc capture cancel; check "and Escape stops it" '"countdown":0' ipc capture status; ipc capture delay 0

echo '{"api":1,"name":"Some","views":{"panels":"Panels.qml"},"draws":["recorder"],"panels":false}' >"$HOME/some/theme.json"; ipc theme set "$HOME/some" >/dev/null; sleep .4
ipc capture start record; sleep .3; check "a theme can draw the recorder: the keys show it first" '"recording":false,"offering":true' ipc capture status; ipc capture start record; sleep .3; check "and put it away" '"offering":false' ipc capture status
