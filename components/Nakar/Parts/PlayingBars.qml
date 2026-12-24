import QtQuick

// Three bars rising and falling: currently playing. Uses its own timer, five times per second: each
// step redraws the whole window. Still when another window is focused or the computer is low on resources.
Row {
    id: bars
    property bool playing: true
    property real t: 180
    height: 14; spacing: 2
    Timer { interval: 200; repeat: true; running: bars.visible && bars.playing && bars.Window.active && !Theme.plain; onTriggered: bars.t += 200 }
    Repeater {
        model: 3
        Rectangle {
            required property int index
            readonly property int leg: 260 + index * 90
            readonly property real phase: bars.t % (2 * leg) / leg
            width: 3; height: 5 + 9 * (phase < 1 ? phase : 2 - phase)
            anchors.bottom: parent.bottom; color: Theme.teal
        }
    }
}
