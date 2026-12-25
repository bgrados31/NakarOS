import QtQuick
import Nakar.Parts

// What goes beside the song, by its name: the lyrics, the queue and, if it has them, the chapters.
Item {
    id: root
    required property var app
    property string shown: ""
    property bool big: false
    property int size: 28
    readonly property var chapters: app.currentTrack && app.currentTrack.chapters || []
    readonly property var tabs: [{ id: "queue", label: qsTr("Queue") }, { id: "lyrics", label: qsTr("Lyrics") }].concat(chapters.length ? [{ id: "chapters", label: qsTr("Chapters") }] : [])
    readonly property var songs: app.queue.items || []
    Lyrics { anchors.fill: parent; anchors.leftMargin: root.big ? 0 : 10; anchors.rightMargin: anchors.leftMargin; visible: root.shown === "lyrics"; app: root.app; big: root.big; size: root.size }
    Item {
        anchors.fill: parent; visible: root.shown === "queue"
        Words { width: parent.width - 80; height: 30; verticalAlignment: Text.AlignVCenter; text: (root.app.queue.sourceName ? qsTr("From: %1").arg(root.app.queue.sourceName) : Format.plural(root.songs.length, qsTr("song"), qsTr("songs"))).toUpperCase(); color: Theme.muted; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.4 }
        Row {
            visible: root.songs.length > 0; anchors.right: parent.right; height: 30
            BarButton { icon: "plus"; tip: qsTr("Save queue as playlist"); onActivated: root.app.openSaveQueueDialog() }
            BarButton { icon: "trash"; danger: true; tip: qsTr("Clear queue"); onActivated: root.app.queueClear() }
        }
        SongList {
            id: queue
            anchors.fill: parent; anchors.topMargin: 38
            app: root.app; compact: true; songs: root.songs; playing: root.app.state.currentIndex ?? -1; movable: 0; removable: true
            ctx: i => ({ queueIndex: i })
            onActivated: i => root.app.playQueueIndex(i)
            onMoved: (a, b) => root.app.queueMove(a, b)
            onRemoved: i => root.app.queueRemove(i)
        }
        ScrollBar { target: queue; anchors { right: parent.right; rightMargin: -11; top: queue.top; bottom: queue.bottom } }
        Words { visible: !root.songs.length; anchors.centerIn: parent; text: qsTr("Queue is empty").toUpperCase(); color: Theme.muted; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.5 }
    }
    ListView {
        id: parts
        anchors.fill: parent; visible: root.shown === "chapters"; clip: true; spacing: 3; boundsBehavior: Flickable.StopAtBounds
        model: root.chapters
        delegate: Item {
            id: part
            required property var modelData
            required property int index
            readonly property real start: modelData.startMs || 0
            readonly property bool on: (root.app.state.posMs || 0) >= start && (index + 1 >= parts.count || (root.app.state.posMs || 0) < (root.chapters[index + 1].startMs || 0))
            width: parts.width; height: 46
            Rectangle { anchors.fill: parent; color: part.on ? Theme.fade(Theme.teal, 0.12) : Theme.lineA(at.containsMouse ? 0.08 : 0.03) }
            Rectangle { width: 4; height: parent.height; color: part.on ? Theme.teal : at.containsMouse ? Theme.red : Theme.creamA(0.15) }
            Words { x: 16; width: 56; anchors.verticalCenter: parent.verticalCenter; big: true; text: Format.clock(part.start); color: part.on ? Theme.teal : Theme.muted; font.pixelSize: 18 }
            Words { x: 76; width: parent.width - 88; anchors.verticalCenter: parent.verticalCenter; text: part.modelData.title || ""; color: part.on ? Theme.teal : Theme.cream; font.pixelSize: 14; font.weight: Font.DemiBold }
            MouseArea { id: at; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.seek(part.start) }
        }
    }
}
