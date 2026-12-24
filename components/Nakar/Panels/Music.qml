// What is playing, with its cover art and progress.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Rectangle {
    id: root
    required property var nakar
    property color tone: Theme.red
    readonly property var m: nakar.system.media
    property real va: 0
    height: m.canSeek ? 104 : 76; radius: 24; color: Theme.fade(Theme.panel, .5)
    Timer { interval: 500; repeat: true; running: root.visible && root.m.canSeek; triggeredOnStart: true; onTriggered: root.va = root.m.position() }
    RoundImage { id: artwork; x: 10; y: 10; width: 56; height: 56; radius: 15; source: root.m.cover; seed: root.m.title; icon: "music"; MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: { root.nakar.panel = ""; root.m.raise() } } }
    Column {
        anchors { left: artwork.right; leftMargin: 12; right: controls.left; rightMargin: 8; verticalCenter: artwork.verticalCenter }
        Say { width: parent.width; text: root.m.title; size: 15; strong: 660 }
        Say { width: parent.width; text: root.m.artist || root.m.app; quiet: true; size: 13 }
    }
    Row {
        id: controls; anchors { right: parent.right; rightMargin: 8; verticalCenter: artwork.verticalCenter }
        RoundButton { size: 38; icon: "prev"; onClicked: root.m.previous() }
        RoundButton { size: 42; icon: root.m.playing ? "pause" : "play"; soft: true; onClicked: root.m.toggle() }
        RoundButton { size: 38; icon: "next"; onClicked: root.m.next() }
    }
    Vessel { visible: root.m.canSeek; x: 14; y: 74; width: parent.width - 28; live: false; color: root.tone; value: root.m.length > 0 ? root.va / root.m.length : 0; onMoved: v => { root.va = v * root.m.length; root.m.seek(root.va) } }
}
