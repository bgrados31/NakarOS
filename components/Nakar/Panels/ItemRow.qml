// A list row: icon, name, detail, and whatever is placed on the right.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    property string icon: ""
    property string title: ""
    property string detail: ""
    property bool chosen: false
    property bool pressable: true
    property real inset: icon ? 46 : 14      // where the words start
    default property alias extra: queue.data
    signal touches()
    signal menu()
    width: parent ? parent.width : 0; height: 48
    Rectangle { anchors.fill: parent; radius: 18; color: root.chosen ? Theme.fade(Theme.red, .16) : Theme.fade(Theme.panel, zone.containsMouse && root.pressable ? .7 : 0); Behavior on color { ColorAnimation { duration: 110 } } }
    VIcon { x: 13; anchors.verticalCenter: parent.verticalCenter; size: 21; name: root.icon || "info"; visible: root.icon !== ""; color: root.chosen ? Theme.accentText : Theme.cream }
    Column {
        anchors { left: parent.left; leftMargin: root.inset; right: queue.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
        Say { width: parent.width; text: root.title; strong: root.chosen ? 660 : 540 }
        Say { visible: text !== ""; width: parent.width; text: root.detail; quiet: true; size: 12 }
    }
    MouseArea { id: zone; anchors.fill: parent; enabled: root.pressable; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: Qt.PointingHandCursor; onClicked: e => e.button === Qt.RightButton ? root.menu() : root.touches() }
    Row { id: queue; anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } spacing: 4 }
}
