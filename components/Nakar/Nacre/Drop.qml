import QtQuick
import Nakar.Parts

// The drop that marks the selection. It slides to the new place in one piece, barely stretched by the haste.
// If that is far it does not sweep across everything in between: it comes in from close by.
Item {
    id: drop
    property real from: 0                // where the selection starts and ends, along the axis of movement
    property real to: 0
    property bool vertical: false
    property bool shown: to > from
    property color color: Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18)
    property real radius: Theme.r((vertical ? width : height) / 2)
    property bool ready: false           // it does not fly in from the corner when it appears
    property var trip: ({a: 0, b: 0, toA: 0, toB: 0, tail: 0})
    property real gone: 1                // how much of the trip is behind
    property real light: 1
    readonly property real eased: 1 - Math.pow(1 - gone, 3)
    readonly property real tail: trip.tail * 4 * gone * (1 - gone)
    readonly property real a: trip.a + (trip.toA - trip.a) * eased - Math.max(0, tail)
    readonly property real b: trip.b + (trip.toB - trip.b) * eased - Math.min(0, tail)
    onFromChanged: Qt.callLater(moves)
    onToChanged: Qt.callLater(moves)
    onShownChanged: Qt.callLater(moves)
    Component.onCompleted: moves()
    function moves() {
        if (!shown) { ready = false; return; }      // it goes out where it was
        if (from === trip.toA && to === trip.toB && ready) return;
        if (!ready || Theme.plain) { slide.stop(); trip = {a: from, b: to, toA: from, toB: to, tail: 0}; gone = 1; light = 1; ready = true; return; }
        const size = to - from, far = from - a;
        let at = a, end = b;
        if (Math.abs(far) > size * 2.5) { at = from - Math.sign(far) * size * 1.2; end = at + size; glow.restart(); }
        trip = {a: at, b: end, toA: from, toB: to, tail: Math.sign(from - at) * Math.min(10, Math.abs(from - at) * 0.12)};
        slide.restart();
    }
    NumberAnimation { id: slide; target: drop; property: "gone"; from: 0; to: 1; duration: 240 }
    NumberAnimation { id: glow; target: drop; property: "light"; from: 0; to: 1; duration: 200 }
    Rectangle {
        x: drop.vertical ? 0 : drop.a; y: drop.vertical ? drop.a : 0
        width: drop.vertical ? drop.width : Math.max(0, drop.b - drop.a); height: drop.vertical ? Math.max(0, drop.b - drop.a) : drop.height
        radius: drop.radius; color: drop.color
        opacity: (drop.shown ? 1 : 0) * drop.light
        Behavior on opacity { enabled: !glow.running; NumberAnimation { duration: 140 } }
        Rectangle { visible: Theme.angular; anchors.bottom: parent.bottom; width: drop.vertical ? 3 : parent.width; height: drop.vertical ? parent.height : 2; color: Theme.red }
    }
}
