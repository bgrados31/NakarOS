import QtQuick

// Thin draggable bar: video or song position (with `handle`), volume.
Item {
    id: bar
    property real value: 0               // 0…1
    property bool handle: false
    property int thickness: 2
    readonly property bool dragging: mouse.pressed
    signal moved(real v)
    Rectangle {
        anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: bar.thickness; color: Theme.creamA(0.25)
        Rectangle { width: parent.width * Math.max(0, Math.min(1, bar.value)); height: parent.height; color: Theme.cream }
    }
    Rectangle {
        visible: bar.handle
        x: bar.width * Math.max(0, Math.min(1, bar.value)) - 6; anchors.verticalCenter: parent.verticalCenter; width: 12; height: 12
        rotation: Theme.angular ? 45 : 0; radius: Theme.angular ? 0 : 6
        color: Theme.navA(0.9); border.width: 2; border.color: Theme.cream
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; cursorShape: Qt.PointingHandCursor; preventStealing: true
        function to(x) { bar.moved(Math.max(0, Math.min(1, x / width))); }
        onPressed: m => to(m.x)
        onPositionChanged: m => { if (pressed) to(m.x); }
    }
}
