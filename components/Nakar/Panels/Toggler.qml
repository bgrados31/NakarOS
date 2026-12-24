import QtQuick
import Nakar.Parts

// On or off: a droplet that stretches as it moves from one side to the other.
Item {
    id: root
    property bool worn: false
    property color tone: Theme.red
    signal changes(bool on)
    width: 48; height: 28
    Accessible.role: Accessible.CheckBox; Accessible.checked: worn
    Rectangle { anchors.fill: parent; radius: 14; color: root.worn ? root.tone : Theme.creamA(.2); Behavior on color { ColorAnimation { duration: 180 } } }
    Rectangle { y: 3; x: root.worn ? parent.width - width - 3 : 3; width: zone.pressed ? 28 : 22; height: 22; radius: 11; color: "#ffffff"; Behavior on x { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } } Behavior on width { NumberAnimation { duration: 120 } } }
    MouseArea { id: zone; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.changes(!root.worn) }
}
