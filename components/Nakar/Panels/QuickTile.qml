// Something that toggles on and off. With `more`, an arrow opens its options; `short` shows just the circle and label below.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    property string icon: "info"
    property string title: ""
    property string detail: ""
    property bool lit: false
    property bool more: false
    property bool short: false
    property color tone: Theme.red
    signal touches()
    signal opens()
    height: short ? 74 : 64
    Accessible.role: Accessible.CheckBox; Accessible.name: title; Accessible.checked: lit
    Rectangle { visible: !root.short; anchors.fill: parent; radius: 22; color: Theme.fade(Theme.panel, zone.containsMouse ? .78 : .5); Behavior on color { ColorAnimation { duration: 120 } } }
    Rectangle {
        id: button
        x: root.short ? (parent.width - width) / 2 : 10; y: root.short ? 0 : 10
        width: root.short ? 50 : 44; height: root.short ? 46 : 44; radius: root.short ? 18 : 22
        color: root.lit ? root.tone : root.short ? Theme.fade(Theme.panel, zone.containsMouse ? .85 : .55) : Theme.creamA(.10)
        scale: zone.pressed && !Theme.plain ? .92 : 1
        Behavior on color { ColorAnimation { duration: 160 } }
        Behavior on scale { NumberAnimation { duration: 110 } }
        VIcon { anchors.centerIn: parent; size: 22; name: root.icon; color: root.lit ? "#ffffff" : Theme.cream }
    }
    Column {
        visible: !root.short
        anchors { left: parent.left; leftMargin: 64; right: parent.right; rightMargin: root.more ? 36 : 10; verticalCenter: parent.verticalCenter }
        Say { width: parent.width; text: root.title; size: 15; strong: 660 }
        Say { visible: text !== ""; width: parent.width; text: root.detail; quiet: true; size: 12 }
    }
    Say { visible: root.short; anchors.bottom: parent.bottom; width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 12; text: root.title }
    MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.touches() }
    RoundButton { visible: root.more; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 34; iconSize: 17; icon: "forward"; tip: qsTr("Options"); onClicked: root.opens() }
}
