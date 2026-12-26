// A Wi-Fi network: touching it enters, and if it asks for a password it is typed right there, with the keyboard already chosen.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: row
    required property var air
    property string name: ""
    readonly property var it: air.list.find(n => n.name === name) || { strength: 0, secure: false, known: false, connected: false }
    readonly property bool bad: air.wrong === name && !it.connected
    property bool asks: false
    width: parent ? parent.width : 0
    function touch() { if (it.connected || air.busy === name) return; if (it.known && !bad || !it.secure) air.join(name, ""); else { asks = !asks; if (asks) key.focusAll(); } }
    onBadChanged: if (bad && it.secure) { asks = true; key.focusAll(); }
    Item {
        width: parent.width; height: 48
        activeFocusOnTab: true
        Accessible.role: Accessible.Button; Accessible.name: row.name
        Keys.onSpacePressed: row.touch()
        Rectangle { anchors.fill: parent; radius: 12; color: Theme.creamA(over.containsMouse || parent.activeFocus ? 0.05 : 0) }
        VIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: "wifi"; size: 20; color: row.it.connected ? Theme.accentText : Theme.cream; opacity: 0.4 + 0.6 * Math.min(1, row.it.strength * 1.3) }
        Say { x: 44; width: Math.min(implicitWidth, parent.width - x - 220); anchors.verticalCenter: parent.verticalCenter; size: 14; strong: 580; text: row.name }
        Say { anchors { right: lock.left; rightMargin: 12; verticalCenter: parent.verticalCenter } width: Math.min(implicitWidth, 200); size: 13; strong: 500; color: row.bad ? Theme.danger : row.it.connected ? Theme.accentText : Theme.muted
            text: row.it.connected ? qsTr("Connected", "installer") : row.air.busy === row.name ? qsTr("Connecting…") : row.bad ? qsTr("Check the password") : "" }
        VIcon { id: lock; anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } name: row.it.connected ? "check" : "lock"; size: 16; opacity: row.it.secure || row.it.connected ? 1 : 0; color: Theme.muted }
        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.touch() }
    }
    Row {
        visible: row.asks && !row.it.connected; x: 44; width: parent.width - 54; height: 50; spacing: 8
        TextField {
            id: key
            width: parent.width - go.width - 8; hint: qsTr("Network password")
            input.echoMode: peek.seen ? TextInput.Normal : TextInput.Password; input.anchors.rightMargin: 36
            onAccepted: go.clicked(null)
            onCancelled: row.asks = false
            RoundButton { id: peek; property bool seen: false; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; on: seen; tip: qsTr("Show password"); onClicked: seen = !seen }
        }
        RoundButton { id: go; size: 42; filled: true; label: qsTr("Join"); enabled: key.text.length >= 8 && row.air.busy !== row.name; onClicked: if (enabled) { row.asks = false; row.air.join(row.name, key.text); } }
    }
}
