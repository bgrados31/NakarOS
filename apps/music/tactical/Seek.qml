import QtQuick
import Nakar.Parts

// Where the song is. While it is dragged it shows where it would land and only then does it jump. `bold`: thick, with its red diamond always there.
Item {
    id: seek
    required property var app
    property bool bold: false
    readonly property real total: app.state.durMs || 0
    readonly property bool can: !!app.state.seekable && total > 0
    readonly property bool hot: can && (mouse.containsMouse || mouse.pressed)
    readonly property real at: held >= 0 ? held : total > 0 ? Math.min(1, (app.state.posMs || 0) / total) : app.state.live ? 1 : 0
    readonly property real ms: at * total
    property real held: -1
    height: 22
    Timer { id: settle; interval: 500; onTriggered: seek.held = -1 }
    Rectangle {
        anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: seek.bold ? (seek.hot ? 7 : 5) : 4
        color: Theme.creamA(seek.hot ? 0.28 : 0.2)
        Rectangle { width: parent.width * seek.at; height: parent.height; color: seek.hot ? (seek.bold ? Theme.white : Theme.teal) : Theme.cream }
    }
    Rectangle {
        readonly property int side: seek.bold ? 16 : 12
        x: parent.width * seek.at - side / 2; anchors.verticalCenter: parent.verticalCenter
        width: side; height: side; rotation: 45; color: seek.bold ? Theme.red : Theme.cream; border.width: 2; border.color: Theme.nav
        opacity: seek.bold && seek.can || seek.hot ? 1 : 0; scale: seek.hot ? (seek.bold ? 1.3 : 1) : seek.bold ? 1 : 0.6
        Behavior on opacity { NumberAnimation { duration: 120 } }
        Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; anchors.topMargin: -4; anchors.bottomMargin: -4
        enabled: seek.can; hoverEnabled: true; preventStealing: true; cursorShape: Qt.PointingHandCursor
        function to(x) { settle.stop(); seek.held = Math.max(0, Math.min(1, x / width)); }
        onPressed: m => to(m.x)
        onPositionChanged: m => { if (pressed) to(m.x); }
        onReleased: { seek.app.seek(seek.held * seek.total); settle.restart(); }
        onCanceled: seek.held = -1
    }
}
