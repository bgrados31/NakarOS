// An app that stays running without a window, by its icon: a click goes to it, and the right button shows what else it can do.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    required property var item               // of `nakar.system.tray`
    property real size: 18
    property bool named: false               // with its name, as one more button of the control center
    readonly property string name: nakar.apps.resident(item).name
    implicitWidth: named ? 54 + Math.ceil(word.implicitWidth) : size + 12; implicitHeight: named ? 42 : size + 12
    Accessible.role: Accessible.Button; Accessible.name: name
    function goes() { nakar.panel = ""; nakar.apps.approach(item) }
    function offers() { nakar.show("control", "app:" + item.id) }
    Rectangle {
        anchors.fill: parent; radius: Theme.r(height / 2)
        color: root.named ? Theme.fade(Theme.panel, zone.containsMouse ? .85 : .5) : Theme.creamA(zone.pressed ? .22 : zone.containsMouse ? .14 : 0)
        scale: zone.pressed && !Theme.plain ? .94 : 1
        Behavior on color { ColorAnimation { duration: 110 } }
        Behavior on scale { NumberAnimation { duration: 110 } }
    }
    Image { x: root.named ? 14 : 6; anchors.verticalCenter: parent.verticalCenter; width: root.size; height: root.size; source: root.item.icon; sourceSize: Qt.size(root.size * 2, root.size * 2) }
    Say { id: word; visible: root.named; x: 14 + root.size + 8; width: parent.width - x - 12; anchors.verticalCenter: parent.verticalCenter; size: 13; text: root.name }
    MouseArea {
        id: zone
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
        onClicked: e => { if (e.button === Qt.MiddleButton) root.item.secondaryActivate(); else if (e.button === Qt.RightButton && root.item.hasMenu || root.item.onlyMenu) root.offers(); else root.goes() }
    }
    Tip { shown: zone.containsMouse && !root.named; text: root.name }
}
