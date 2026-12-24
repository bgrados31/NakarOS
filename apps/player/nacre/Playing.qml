import QtQuick
import Nakar.Parts

// Now-playing indicator: three drops rising and falling; still when paused.
Row {
    id: mark
    property bool running: false
    property color color: Theme.accentText
    property real size: 16
    spacing: size * 0.16
    height: size
    Repeater {
        model: 3
        Rectangle {
            id: bar
            required property int index
            property real k: 0.35
            anchors.verticalCenter: parent.verticalCenter
            width: mark.size * 0.2; radius: width / 2; color: mark.color
            height: Math.max(width, mark.size * k)
            SequentialAnimation on k {
                running: mark.running && mark.visible && !Theme.plain; loops: Animation.Infinite
                onRunningChanged: if (!running) bar.k = [0.45, 0.8, 0.45][bar.index]
                NumberAnimation { to: 1; duration: 340 + bar.index * 90; easing.type: Easing.InOutSine }
                NumberAnimation { to: 0.3; duration: 420 - bar.index * 60; easing.type: Easing.InOutSine }
            }
        }
    }
}
