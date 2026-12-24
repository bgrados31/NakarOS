import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Many apps: only visible cards exist. `head` goes before them and scrolls along.
GridView {
    id: grid
    required property var app
    property alias head: over.data
    property bool plain: false           // without the notes explaining what each one is for
    property real foot: Theme.rim
    readonly property Columns sets: Columns { width: grid.width - 2 * Theme.rim; want: 330 }
    signal reached()                     // near the end: load more
    anchors.fill: parent
    leftMargin: Theme.rim; rightMargin: Theme.rim - sets.gap - 0.5; topMargin: Theme.under; bottomMargin: foot + Theme.rim
    cellWidth: sets.w + sets.gap; cellHeight: 104 + Theme.gutter
    boundsBehavior: Flickable.StopAtBounds
    cacheBuffer: 400
    onContentYChanged: if (contentHeight > 0 && contentY + height > contentHeight - 600) reached()
    onLeftMarginChanged: contentX = -leftMargin      // otherwise it stays shifted by the previous margin
    header: Item { width: grid.width - 2 * Theme.rim; height: over.height }
    Column { id: over; parent: grid.contentItem; y: grid.originY; width: grid.sets.width }
    delegate: Item {
        required property var modelData
        width: grid.cellWidth; height: grid.cellHeight
        AppCard { app: grid.app; plain: grid.plain; item: parent.modelData; width: grid.sets.w; x: Math.round(parent.x) - parent.x }
    }
    ScrollBar { parent: grid.parent; target: grid; anchors.right: parent.right; anchors.rightMargin: 3; y: Theme.under; height: parent.height - y - grid.foot; visible: grid.visible }
}
