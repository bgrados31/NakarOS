import QtQuick
import Nakar.Parts

// Page thumbnails: a column beside the document for jumping, or the full table (`table`) for reordering, rotating, and removing.
// Click selects, Ctrl and Shift extend, and dragging reorders. `sel`: selected pages.
Item {
    id: list
    required property var app
    readonly property var doc: app.doc
    property bool table: false
    property real headroom: 0
    property real footroom: 0
    property real cell: 150
    property var sel: []
    property int anchor: 0
    property int cursor: 0
    readonly property int cur: app.paper ? app.paper.page : 0
    readonly property int perRow: Math.max(1, Math.floor((width - 16) / cell))
    // each slot is as tall as the tallest page aspect ratio (up to twice its width)
    readonly property real ratio: { let m = 0.5; doc.sizes.forEach(s => m = Math.max(m, s[1] / s[0])); return Math.min(1.6, m); }
    readonly property alias view: grid
    clip: true
    onCurChanged: if (!table && grid.contentHeight > height) grid.positionViewAtIndex(cur, GridView.Contain)
    onTableChanged: { sel = []; cursor = cur; if (table) Qt.callLater(() => grid.positionViewAtIndex(cur, GridView.Contain)); }
    Connections { target: list.doc; function onEpochChanged() { list.sel = list.sel.filter(p => p < list.doc.pages); } }
    function all() { sel = Array.from({ length: doc.pages }, (_, i) => i); }
    function tap(p, mods) {
        if (mods & Qt.ShiftModifier) { const a = Math.min(anchor, p), b = Math.max(anchor, p); sel = Array.from({ length: b - a + 1 }, (_, i) => a + i); }
        else if (mods & Qt.ControlModifier) { sel = sel.indexOf(p) >= 0 ? sel.filter(x => x !== p) : sel.concat([p]); anchor = p; }
        else { sel = table ? [p] : []; anchor = p; if (!table) app.paper.goTo(p, 0); }
        cursor = p;
    }
    function key(k, mods) {
        const d = { [Qt.Key_Right]: 1, [Qt.Key_Left]: -1, [Qt.Key_Down]: grid.across, [Qt.Key_Up]: -grid.across, [Qt.Key_PageDown]: grid.across * 3, [Qt.Key_PageUp]: -grid.across * 3, [Qt.Key_Home]: -1e6, [Qt.Key_End]: 1e6 }[k];
        if (d) { const to = Math.max(0, Math.min(doc.pages - 1, cursor + d)); if ((mods & Qt.AltModifier) && sel.length) app.actions.act("pMove:" + (d > 0 ? Math.min(doc.pages, Math.max(...sel) + 1 + d) : Math.max(0, Math.min(...sel) + d))); else tap(to, mods & Qt.ShiftModifier); grid.positionViewAtIndex(to, GridView.Contain); return true; }
        if (k === Qt.Key_Return || k === Qt.Key_Enter) { const p = cursor; app.toggleArranging(); app.paper.goTo(p, 0); return true; }
        return false;
    }

    // ── reorder by dragging ──
    property int gapAt: -1                       // before which page they will land
    property bool moving: false
    property point pointer: Qt.point(0, 0)

    GridView {
        id: grid
        readonly property int across: Math.max(1, Math.floor(width / cellWidth))
        anchors.fill: parent; anchors.leftMargin: edge; anchors.rightMargin: edge
        // when reordering, the sheets (with 12 px padding) start and end at the window margin
        readonly property int edge: list.table && !Theme.angular ? Theme.rim - 12 : 8
        topMargin: list.headroom - (list.table && !Theme.angular ? 10 : 0); bottomMargin: list.footroom
        cellWidth: list.table && !Theme.angular ? (width - 0.01) / list.perRow : Math.floor((width - 0.01) / list.perRow); cellHeight: (cellWidth - 24) * list.ratio + 38
        model: list.doc.pages; boundsBehavior: Flickable.StopAtBounds; reuseItems: true; cacheBuffer: 400
        acceptedButtons: Qt.NoButton
        delegate: Item {
            id: one
            required property int index
            readonly property var size: list.doc.sizes[index] || [1, 1.4]
            readonly property bool on: list.table ? list.sel.indexOf(index) >= 0 : index === list.cur || list.sel.indexOf(index) >= 0
            width: grid.cellWidth; height: grid.cellHeight
            opacity: list.moving && list.sel.indexOf(index) >= 0 ? 0.35 : 1
            Rectangle { anchors.fill: parent; anchors.margins: 3; radius: Theme.angular ? 0 : 14; color: one.on ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.15) : Theme.creamA(mouse.containsMouse ? 0.06 : 0); border.width: Theme.angular && one.on ? 1 : 0; border.color: Theme.red }
            Mini {
                id: sheet
                readonly property real w: Math.min(grid.cellWidth - 24, (grid.cellHeight - 38) * one.size[0] / one.size[1])
                app: list.app; page: one.index; active: list.visible && !one.away
                anchors.horizontalCenter: parent.horizontalCenter; y: 10 + (grid.cellHeight - 38 - height) / 2; width: w; height: w * one.size[1] / one.size[0]
            }
            property bool away: false
            GridView.onPooled: away = true
            GridView.onReused: away = false
            Text { anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: 7; text: one.index + 1; color: one.on ? Theme.cream : Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: one.on ? 700 : 520 }
            Rectangle { visible: noted > 0; readonly property int noted: list.doc.notes.reduce((n, x) => n + (x.page === one.index ? 1 : 0), 0); x: sheet.x + sheet.width - 6; y: sheet.y - 4; width: 10; height: 10; radius: Theme.angular ? 0 : 5; color: Theme.red }
            Rectangle { visible: (list.doc.hitsOf[one.index] || []).length > 0; x: sheet.x - 4; y: sheet.y - 4; width: 10; height: 10; radius: Theme.angular ? 0 : 5; color: "#ffb52e" }
            MouseArea {
                id: mouse
                anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; preventStealing: true
                property point from
                onPressed: ev => { list.app.refocus(); from = Qt.point(ev.x, ev.y); if (ev.button === Qt.RightButton && list.table && list.sel.indexOf(one.index) < 0) list.tap(one.index, 0); }
                onPositionChanged: ev => {
                    if (!(pressedButtons & Qt.LeftButton) || !list.doc.canEdit || !list.table) return;
                    if (!list.moving) { if (Math.abs(ev.x - from.x) + Math.abs(ev.y - from.y) < 8) return; if (list.sel.indexOf(one.index) < 0) list.tap(one.index, 0); list.moving = true; }
                    list.pointer = mapToItem(list, ev.x, ev.y);
                    list.aim();
                }
                onReleased: ev => {
                    if (list.moving) { const at = list.gapAt; list.moving = false; list.gapAt = -1; if (at >= 0) list.app.actions.act("pMove:" + at); return; }
                    if (ev.button === Qt.LeftButton && containsMouse) list.tap(one.index, ev.modifiers);
                    else if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); list.app.menu.openAt(p.x, p.y, list.table ? list.app.pagesMenu() : list.app.pageMenu(null, null)); }
                }
                onCanceled: { list.moving = false; list.gapAt = -1; }
                onDoubleClicked: if (list.table) list.key(Qt.Key_Return, 0)
            }
        }
    }
    function aim() {
        const p = list.mapToItem(grid.contentItem, pointer.x, pointer.y), c = Math.max(0, Math.min(grid.across, Math.round(p.x / grid.cellWidth))), r = Math.max(0, Math.floor(p.y / grid.cellHeight));
        gapAt = Math.max(0, Math.min(doc.pages, r * grid.across + c));
    }
    Timer {
        interval: 16; repeat: true; running: list.moving
        onTriggered: { const y = list.pointer.y, d = y < list.headroom + 40 ? -9 : y > list.height - list.footroom - 40 ? 9 : 0; if (d) { grid.contentY = Math.max(-grid.topMargin, Math.min(Math.max(-grid.topMargin, grid.contentHeight + grid.bottomMargin - grid.height), grid.contentY + d)); list.aim(); } }
    }
    // where they will land
    Rectangle {
        parent: grid.contentItem
        visible: list.gapAt >= 0
        readonly property int row: list.gapAt === list.doc.pages && list.gapAt % grid.across === 0 && list.gapAt > 0 ? Math.floor((list.gapAt - 1) / grid.across) : Math.floor(list.gapAt / grid.across)
        x: (list.gapAt - row * grid.across) * grid.cellWidth - 2; y: row * grid.cellHeight + 8; width: 4; height: grid.cellHeight - 30; radius: 2; color: Theme.red
    }
    Rectangle {
        visible: list.moving
        x: list.pointer.x + 14; y: list.pointer.y + 12; width: tag.implicitWidth + 24; height: 32; radius: Theme.angular ? 0 : 16; color: Theme.red
        Text { id: tag; anchors.centerIn: parent; text: Format.plural(list.sel.length, qsTr("page"), qsTr("pages")); color: Theme.redText; font.family: Theme.ui; font.pixelSize: 13; font.weight: 650 }
    }
    ScrollBar { target: grid; anchors.right: parent.right; anchors.top: parent.top; anchors.topMargin: Math.max(2, list.headroom - 8); anchors.bottom: parent.bottom; anchors.bottomMargin: 2 }
}
