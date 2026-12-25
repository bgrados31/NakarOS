import QtQuick
import Nakar.Parts

// A control of the player: under the pointer a faint diamond comes up behind it and it grows a little; `on`, in red with its mark below.
Item {
    id: btn
    property string icon: ""
    property string tip: ""
    property string badge: ""
    property bool on: false
    property color ink: on ? Theme.red : Theme.cream
    signal clicked()
    readonly property bool hot: mouse.containsMouse && enabled
    width: 36; height: 48
    opacity: enabled ? 1 : 0.35
    Rectangle {
        anchors.centerIn: parent; width: 30; height: 30; rotation: 45
        color: Theme.lineA(mouse.pressed ? 0.2 : 0.11); border.width: 1; border.color: Theme.lineA(0.18)
        opacity: btn.hot ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 120 } }
    }
    VIcon {
        anchors.centerIn: parent; name: btn.icon; size: 20; color: btn.on ? btn.ink : btn.hot ? Theme.white : btn.ink
        scale: mouse.pressed ? 0.9 : btn.hot ? 1.12 : 1
        Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }
    }
    Words { visible: btn.badge !== ""; x: 26; y: 10; text: btn.badge; color: btn.ink; font.pixelSize: 10; font.weight: Font.Bold }
    Rectangle { visible: btn.on; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: 4; width: 5; height: 5; rotation: 45; color: Theme.red }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: btn.clicked() }
    Tip { shown: btn.hot; text: btn.tip; side: "above" }
}
