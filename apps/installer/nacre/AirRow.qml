// A Wi-Fi network: touching it enters, and if it asks for a password it is typed right there. If it was not the one, it stays, to correct it.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Rectangle {
    id: row
    required property var air
    property string name: ""
    readonly property var it: air.list.find(n => n.name === name) || { strength: 0, secure: false, known: false, connected: false }
    readonly property bool bad: air.wrong === name && !it.connected
    readonly property bool busy: air.busy === name
    property bool asks: false
    readonly property bool open: asks && !it.connected
    function touch() { if (it.connected || busy) return; if (it.known && !bad || !it.secure) air.join(name, ""); else { asks = !asks; if (asks) key.start(); } }
    onBadChanged: if (bad && it.secure) { asks = true; key.seen = true; key.start(); key.shake(); }
    height: head.height + (open ? 52 + 10 + (bad ? 28 : 0) : 0); radius: 22; color: open ? "#14bee8e8" : "transparent"; clip: true
    Behavior on height { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
    Tap {
        id: head
        width: parent.width; height: 52; radius: 18; bare: true; name: row.name; color: hot && !row.open ? "#21bee8e8" : "transparent"
        onClicked: row.touch()
        Row {
            x: 18; anchors.verticalCenter: parent.verticalCenter; height: 14; spacing: 2.5
            Repeater { model: 4; Rectangle { required property int index; anchors.bottom: parent.bottom; width: 3.5; height: 5 + index * 3; radius: 2; color: index < Math.max(1, Math.ceil(row.it.strength * 4)) ? Ink.foam : "#40dcf5f5" } }
        }
        Line { x: 52; width: Math.min(implicitWidth, parent.width - 220); anchors.verticalCenter: parent.verticalCenter; strong: 620; text: row.name }
        Line { visible: text !== ""; anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } color: row.it.connected ? Ink.good : Ink.dim; text: row.it.connected ? qsTr("Connected", "installer") : row.busy ? qsTr("Connecting…") : !row.it.secure ? qsTr("Open", "network") : "" }
        VIcon { visible: row.it.secure && !row.it.connected && !row.busy && !row.open; anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter } name: "lock"; size: 18; color: Ink.dim }
    }
    Field {
        id: key
        visible: row.open
        x: 8; y: 52; width: parent.width - 16; secret: true; hint: qsTr("Password"); name: qsTr("Network password")
        onAccepted: go.clicked()
        onCancelled: row.asks = false
        Tap { id: go; on: true; width: 42; height: 42; radius: 21; name: qsTr("Join"); enabled: key.text.length >= 8 && !row.busy; opacity: enabled ? 1 : 0.35; VIcon { anchors.centerIn: parent; name: "forward"; size: 18; color: Ink.deep } onClicked: if (enabled) row.air.join(row.name, key.text) }
    }
    Line { visible: row.open && row.bad; x: 24; y: 52 + 52 + 6; size: 14; color: Ink.bad; text: qsTr("That is not it. Correct it and try again") }
}
