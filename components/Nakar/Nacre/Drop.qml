import QtQuick
import Nakar.Parts

// The drop that marks the selection. When moving it stretches: the leading edge runs and the trailing edge follows.
Item {
    id: drop
    property real from: 0                // where the selection starts and ends, along the axis of movement
    property real to: 0
    property bool vertical: false
    property bool shown: to > from
    property color color: Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18)
    property real radius: Theme.r((vertical ? width : height) / 2)
    property bool ready: false           // does not fly in from the corner on appear
    property real a: from
    property real b: to
    property bool ahead: true
    onFromChanged: { ahead = from > a; a = from; if (!ready) Qt.callLater(() => drop.ready = true); }
    onToChanged: b = to
    Behavior on a { enabled: drop.ready && !Theme.plain; NumberAnimation { duration: drop.ahead ? 340 : 190; easing.type: Easing.OutCubic } }
    Behavior on b { enabled: drop.ready && !Theme.plain; NumberAnimation { duration: drop.ahead ? 190 : 340; easing.type: Easing.OutCubic } }
    Rectangle {
        x: drop.vertical ? 0 : drop.a; y: drop.vertical ? drop.a : 0
        width: drop.vertical ? drop.width : Math.max(0, drop.b - drop.a); height: drop.vertical ? Math.max(0, drop.b - drop.a) : drop.height
        radius: drop.radius; color: drop.color
        opacity: drop.shown ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 140 } }
        Rectangle { visible: Theme.angular; anchors.bottom: parent.bottom; width: drop.vertical ? 3 : parent.width; height: drop.vertical ? parent.height : 2; color: Theme.red }
    }
}
