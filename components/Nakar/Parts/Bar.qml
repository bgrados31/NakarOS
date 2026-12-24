import QtQuick

// Progress or fill level, from 0 to 1.
Rectangle {
    id: bar
    property real value: 0
    property color tint: Theme.red
    implicitHeight: 4; radius: Theme.angular ? 0 : height / 2
    color: Theme.creamA(0.12)
    Rectangle {
        id: done
        height: parent.height; radius: parent.radius; color: bar.tint
        width: parent.width * Math.max(0, Math.min(1, bar.value))
        Behavior on width { id: slide; enabled: !Theme.plain && Math.abs((slide.targetValue ?? 0) - done.width) > 6; NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
    }
}
