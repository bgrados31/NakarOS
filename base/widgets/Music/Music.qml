import QtQuick
import Nakar.Widgets

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    readonly property var m: nakar.system.media
    readonly property bool has: m.present
    readonly property bool plays: m.playing
    readonly property string title: m.title
    readonly property string artist: m.artist || m.app
    readonly property string artwork: m.cover
    readonly property real duration: m.length
    readonly property bool canSearch: m.canSeek
    property real position: 0
    readonly property real progress: duration > 0 ? Math.max(0, Math.min(1, position / duration)) : 0

    function read() { position = m.present ? m.position() : 0 }
    Component.onCompleted: read()
    Connections {
        target: root.m
        function onPresentChanged() { root.read() }
        function onTitleChanged() { root.read() }
        function onPlayingChanged() { root.read() }
        function onLengthChanged() { root.read() }
    }
    Timer {
        interval: 1000; repeat: true
        running: root.visible && root.has && root.plays && root.canSearch && root.nakar.quality !== "light"
        onTriggered: root.read()
    }

    function toggle() { m.toggle() }
    function next() { m.next() }
    function previous() { m.previous() }
    function seekTo(v) {
        if (!canSearch || duration <= 0) return
        const s = Math.max(0, Math.min(1, v)) * duration
        position = s
        m.seek(s)
    }
    function open() {
        if (has) m.raise()
        else nakar.launch("music")
    }
}
