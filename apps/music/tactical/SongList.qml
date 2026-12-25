import QtQuick
import Nakar.Parts

// Songs one under another. From `movable` on they are put in another place by their grip, and a teal line says where they would land.
ListView {
    id: list
    required property var app
    property var songs: []
    property bool compact: false
    property int playing: -1             // which one plays; without it, by its id
    property int movable: -1
    property bool removable: false
    property var ctx: i => ({})
    signal activated(int i)
    signal moved(int from, int to)
    signal removed(int i)
    property int from: -1
    property int to: -1
    property real edge: 0
    function place(y) {
        const p = mapFromItem(null, 0, y).y;
        edge = p < 30 ? -1 : p > height - bottomMargin - 30 ? 1 : 0;
        let i = indexAt(10, p + contentY);
        if (i < 0) i = p + contentY < 10 ? 0 : count;
        else { const it = itemAtIndex(i); if (it && p + contentY > it.y + it.height / 2) i++; }
        to = Math.max(movable, Math.min(count, i));
    }
    clip: true; spacing: compact ? 3 : 4; boundsBehavior: Flickable.StopAtBounds
    model: songs
    delegate: MatchRow {
        required property var modelData
        required property int index
        width: list.width; app: list.app; compact: list.compact
        track: modelData.track || modelData; num: index + 1; ctx: list.ctx(index)
        current: list.playing >= 0 ? index === list.playing : !!list.app.currentTrack && list.app.currentTrack.id === track.id
        movable: list.movable >= 0 && index >= list.movable
        removable: list.removable && index !== list.playing
        onActivated: list.activated(index)
        onRemoved: list.removed(index)
        onGrabbed: { list.from = index; list.to = -1; }
        onDragged: y => list.place(y)
        onDropped: { const a = list.from, b = list.to > a ? list.to - 1 : list.to; list.from = list.to = -1; list.edge = 0; if (a >= 0 && b >= 0 && a !== b) list.moved(a, b); }
    }
    Timer { interval: 30; repeat: true; running: list.from >= 0 && list.edge !== 0; onTriggered: list.contentY = Math.max(list.originY, Math.min(list.originY + Math.max(0, list.contentHeight - list.height + list.bottomMargin), list.contentY + 9 * list.edge)) }
    Rectangle {
        readonly property Item by: list.to < 0 ? null : list.itemAtIndex(Math.min(list.to, list.count - 1))
        parent: list.contentItem
        visible: list.from >= 0 && !!by; z: 5; width: list.width; height: 3; color: Theme.teal
        y: !by ? 0 : list.to < list.count ? by.y - 3 : by.y + by.height
    }
}
