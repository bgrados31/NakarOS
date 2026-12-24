import QtQuick

// What the mouse does on a card or row: select, open, drag, and, if it is a folder, accept files.
Item {
    id: pick
    required property var app
    required property var entry
    required property Item face            // what shows while dragging
    readonly property bool hovered: mouse.containsMouse
    readonly property bool dropHot: spot.containsDrag
    anchors.fill: parent
    // the drag belongs to the window (Drops): this card may disappear while it lasts
    Item { id: proxy; property var shot: null }
    DropSpot { id: spot; anchors.fill: parent; app: pick.app; path: pick.entry.path; enabled: pick.entry.isDir && !pick.app.inTrash; onWaited: pick.app.navigate(path) }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
        acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
        drag.target: pick.app.inTrash ? null : proxy; drag.threshold: 10
        // pulling something out of an archive takes time: if released earlier, `letGo` drops it
        drag.onActiveChanged: if (drag.active) pick.app.drops.start(pick.entry, proxy.shot); else if (pick.app.drops.letGo) pick.app.drops.letGo()
        onPressed: ev => {
            proxy.x = 0; proxy.y = 0;
            if (ev.button === Qt.LeftButton) pick.face.grabToImage(r => proxy.shot = r, Qt.size(pick.face.width / 2, pick.face.height / 2));
        }
        onClicked: ev => pick.app.click(pick.entry, ev.button, ev.modifiers, pick.mapToItem(null, ev.x, ev.y))
        onDoubleClicked: ev => { if (ev.button === Qt.LeftButton) pick.app.openEntry(pick.entry); }
    }
}
