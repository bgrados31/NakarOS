// Lock, sleep, log out, restart, and shut down. Actions that close apps give a few seconds to cancel.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var session: nakar.system.session
    property string request: ""
    property int remain: 0
    readonly property var phrases: ({logout: qsTr("Logging out in %1"), reboot: qsTr("Restarting in %1"), shutdown: qsTr("Shutting down in %1")})
    implicitHeight: 116
    Component.onCompleted: if (nakar.panelPage) asks(nakar.panelPage)
    function asks(what) { if (what in phrases) { request = what; remain = 8 } else { nakar.panel = ""; session.go(what) } }
    function ya() { const q = request; request = ""; nakar.panel = ""; session.go(q) }
    Timer { interval: 1000; repeat: true; running: root.request !== ""; onTriggered: if (--root.remain <= 0) root.ya() }
    Row {
        id: row
        anchors.centerIn: parent; visible: root.request === ""
        Repeater {
            model: [["lock", qsTr("Lock"), "lock"], ["sleep", qsTr("Sleep"), "suspend"], ["exit", qsTr("Log out"), "logout"], ["refresh", qsTr("Restart"), "reboot"], ["power", qsTr("Shut down"), "shutdown"]].filter(o => root.session.can[o[2]] !== false)
            Item {
                id: one
                required property var modelData
                width: Math.min(102, root.width / 5); height: 100
                Accessible.role: Accessible.Button; Accessible.name: modelData[1]
                Rectangle { anchors.horizontalCenter: parent.horizontalCenter; y: 4; width: 62; height: 62; radius: 31; color: one.modelData[2] === "shutdown" ? zone.containsMouse ? Qt.lighter(Theme.red, 1.08) : Theme.red : Theme.fade(Theme.panel, zone.containsMouse ? .95 : .6); scale: zone.pressed && !Theme.plain ? .92 : 1; Behavior on scale { NumberAnimation { duration: 110 } } VIcon { anchors.centerIn: parent; size: 28; name: one.modelData[0]; color: one.modelData[2] === "shutdown" ? Theme.redText : Theme.cream } }
                Say { y: 76; width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 13; text: one.modelData[1] }
                MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.asks(one.modelData[2]) }
            }
        }
    }
    Column {
        anchors.centerIn: parent; spacing: 14; visible: root.request !== ""
        Say { anchors.horizontalCenter: parent.horizontalCenter; title: true; size: 20; text: root.phrases[root.request] ? root.phrases[root.request].arg(root.remain) : "" }
        Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 8; RoundButton { size: 42; soft: true; label: qsTr("Cancel"); onClicked: root.request = "" } RoundButton { size: 42; filled: true; label: qsTr("Now"); onClicked: root.ya() } }
    }
}
