import QtQuick
import Nakar.Parts

// Play and pause in a diamond: under the pointer it turns red and another one opens around it; pressing sinks it.
Item {
    id: btn
    required property var app
    property real side: 30
    property real glyph: 14
    width: side * 1.5; height: Math.max(48, side * 1.42)
    Rectangle {
        anchors.centerIn: parent; width: btn.side + 12; height: width; rotation: 45
        color: "transparent"; border.width: 1; border.color: Theme.creamA(0.55)
        opacity: mouse.containsMouse ? 1 : 0; scale: mouse.containsMouse ? 1 : 0.8
        Behavior on opacity { NumberAnimation { duration: 140 } }
        Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
    }
    Item {
        anchors.fill: parent; scale: mouse.pressed ? 0.92 : 1
        Behavior on scale { NumberAnimation { duration: 100 } }
        Rectangle { anchors.centerIn: parent; width: btn.side; height: width; rotation: 45; color: mouse.containsMouse ? Theme.red : Theme.cream; Behavior on color { ColorAnimation { duration: 120 } } }
        VIcon { anchors.centerIn: parent; name: btn.app.playing ? "pause" : "play"; size: btn.glyph; color: mouse.containsMouse ? Theme.redText : Theme.nav }
    }
    Accessible.role: Accessible.Button; Accessible.name: app.playing ? qsTr("Pause · Space") : qsTr("Play · Space")
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: btn.app.togglePlay() }
    Tip { shown: mouse.containsMouse; text: btn.app.playing ? qsTr("Pause · Space") : qsTr("Play · Space"); side: "above" }
}
