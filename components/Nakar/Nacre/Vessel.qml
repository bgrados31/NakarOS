import QtQuick
import Nakar.Parts

// A glass slider that fills up: position, volume, or an adjustment. With `center` it fills from the middle, for -1 to 1 values.
// Thickens on hover; the wheel nudges it slightly. `released` fires on release.
Item {
    id: glass
    property real value: 0
    property bool center: false
    property real thick: 6
    property real step: center ? 0.05 : 0.05
    property color color: Theme.red
    property bool live: true             // fires while dragging; otherwise, only on release
    readonly property bool dragging: mouse.pressed
    property real held: 0
    readonly property real shown: dragging ? held : value
    readonly property real at: center ? (shown + 1) / 2 : shown
    signal moved(real v)
    signal released(real v)
    signal reset()                       // doble clic
    implicitHeight: 24
    opacity: enabled ? 1 : 0.4
    Rectangle {
        id: tube
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width; height: glass.thick + (mouse.containsMouse || glass.dragging ? 4 : 0); radius: height / 2
        color: Theme.creamA(0.14)
        Behavior on height { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
        Rectangle {
            readonly property real p: Math.max(0, Math.min(1, glass.at)) * parent.width
            x: glass.center ? Math.min(p, parent.width / 2) : 0
            width: glass.center ? Math.abs(p - parent.width / 2) : Math.max(p > 0 ? parent.height : 0, p)
            height: parent.height; radius: glass.center ? 0 : height / 2; color: glass.color
        }
        Rectangle { visible: glass.center; x: parent.width / 2 - 1; width: 2; height: parent.height; color: Theme.creamA(0.4) }
    }
    Rectangle {
        readonly property bool big: mouse.containsMouse || glass.dragging || glass.center
        x: Math.max(0, Math.min(1, glass.at)) * (glass.width - width); anchors.verticalCenter: parent.verticalCenter
        width: 16; height: 16; radius: 8; color: Theme.dark ? Theme.cream : "#ffffff"; border.width: 1; border.color: Theme.creamA(0.18)
        scale: big ? 1 : 0
        Behavior on scale { NumberAnimation { duration: 140 } }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: Qt.PointingHandCursor
        function to(x) {
            let v = Math.max(0, Math.min(1, (x - 8) / Math.max(1, width - 16)));
            if (glass.center) { v = v * 2 - 1; if (Math.abs(v) < 0.04) v = 0; }
            glass.held = v;
            if (glass.live) glass.moved(v);
        }
        onPressed: m => to(m.x)
        onPositionChanged: m => { if (pressed) to(m.x); }
        onReleased: { glass.released(glass.held); if (!glass.live) glass.moved(glass.held); }
        onDoubleClicked: glass.reset()
        onWheel: w => glass.moved(Math.max(glass.center ? -1 : 0, Math.min(1, glass.value + (w.angleDelta.y > 0 ? 1 : -1) * glass.step)))
    }
}
