import QtQuick
import Nakar.Parts
import "Layout.js" as Layout

// A folder's files, laid out in groups and columns, for either of the two faces. Behavior lives here
// (layout, box select, drop, auto-scroll); each face supplies the card size and how it is drawn:
//   cell: Slot { id: s; field: campo; Tarjeta { entry: s.entry } }      heading: what goes above each group
// Only visible cards exist: ones leaving at the top are reused at the bottom, so a folder with thousands of files weighs
// the same as a small one.
Item {
    id: field
    required property var app
    property Component cell
    property Component heading: null         // receives `modelData`, the group
    property alias above: over.data          // what goes before the files and scrolls with them
    property real aboveH: 0                  // and its height
    property real leadH: 0                   // gap between what precedes and the files, for list headers
    property alias ground: floor.data        // behind the files, and scrolls with them
    // ── medidas ──
    property int pad: 22
    property int edge: pad                   // margin of what goes before the files
    property real headroom: pad                  // padding above and below: islands can float there
    property real footroom: pad
    property int cardW: 200
    property int cardH: 100
    property real colGap: 0
    property int rowGap: 0
    property int titleH: 0
    property int groupGap: 0
    property bool centered: true             // if there is room left, centered; otherwise, from the left
    property color boxColor: Theme.red

    property var groups: []
    property var flat: []
    property real contentH: 0
    property real startX: 0
    property int columns: 1
    property int rev: 0                      // changes on each layout pass: cards recheck their position
    readonly property alias view: flick
    readonly property alias first: flick.first
    readonly property alias pool: flick.pool
    readonly property alias dropping: spot.containsDrag
    clip: true

    onCardWChanged: soon.restart()
    onCardHChanged: soon.restart()
    onWidthChanged: soon.restart()
    onHeadroomChanged: soon.restart()
    onFootroomChanged: soon.restart()
    onAboveHChanged: soon.restart()
    onLeadHChanged: soon.restart()
    onPadChanged: soon.restart()
    onColGapChanged: soon.restart()
    onCenteredChanged: soon.restart()
    Component.onCompleted: soon.restart()
    Timer { id: soon; interval: 0; onTriggered: field.arrange() }
    Connections { target: field.app.listing; function onChanged() { soon.stop(); field.arrange(); } }
    function arrange() {
        if (flick.width <= 0) return;
        const r = Layout.arrange(app.listing.blocks, { width: flick.width, pad: pad, top: headroom + aboveH + leadH, bottom: footroom, centered: centered, cardW: cardW, cardH: cardH,
                                                       colGap: colGap, rowGap: rowGap, titleH: titleH, groupGap: groupGap });
        groups = r.groups; flat = r.flat; startX = r.left; columns = r.cols; contentH = r.contentH;
        rev++;
        app.arranged();
    }

    function xOf(col) { return startX + Math.round(col * (cardW + colGap)); }
    function rectOf(e) { return Qt.rect(xOf(e.col), e.y, cardW, cardH); }
    function scrollTo(y) { flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, y)); }
    function ensure(p) {
        const e = app.sel.byPath[p], room = 28 + leadH;
        if (!e) return;
        if (e.y - headroom - room < flick.contentY) scrollTo(e.fi < columns ? 0 : e.y - headroom - room);
        else if (e.y + cardH + footroom > flick.contentY + flick.height) scrollTo(e.y + cardH + footroom - flick.height);
    }
    // center of a card in the window, to open its menu with the keyboard
    function middle(e) { const r = rectOf(e); return flick.contentItem.mapToItem(null, r.x + Math.min(r.width / 2, 160), r.y + r.height / 2); }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width; contentHeight: Math.max(height, field.contentH)
        boundsBehavior: Flickable.StopAtBounds
        // Ctrl and wheel: bigger or smaller cards
        WheelHandler { acceptedModifiers: Qt.ControlModifier; onWheel: ev => field.app.setZoom(field.app.zoom + (ev.angleDelta.y > 0 ? 0.1 : -0.1)) }

        // empty area: click clears selection; right-click opens folder menu; drag draws a selection box
        MouseArea {
            id: blank
            width: flick.width; height: flick.contentHeight
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            preventStealing: true
            property bool boxed: false
            property real lastX: 0
            property real lastY: 0
            onPressed: ev => { boxed = false; if (ev.button === Qt.LeftButton) field.app.sel.boxStart(ev.x, ev.y, !!(ev.modifiers & (Qt.ControlModifier | Qt.ShiftModifier))); }
            onPositionChanged: ev => { lastX = ev.x; lastY = ev.y; field.app.sel.boxMove(ev.x, ev.y, field.rectOf); }
            onReleased: boxed = field.app.sel.boxEnd()
            onCanceled: field.app.sel.boxEnd()
            onClicked: ev => {
                field.app.refocus();
                if (boxed) return;
                field.app.sel.clear();
                if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); field.app.menu.openAt(p.x, p.y, field.app.folderMenu()); }
            }
            // when the box nears an edge the page scrolls on its own
            Timer {
                interval: 16; repeat: true; running: field.app.sel.boxing
                onTriggered: {
                    const v = blank.lastY - flick.contentY, edge = 40, was = flick.contentY;
                    const d = v < edge ? -(edge - v) / 2 - 2 : v > flick.height - edge ? (v - flick.height + edge) / 2 + 2 : 0;
                    if (!d) return;
                    field.scrollTo(was + Math.max(-30, Math.min(30, d)));
                    if (flick.contentY === was) return;
                    blank.lastY += flick.contentY - was;
                    field.app.sel.boxMove(blank.lastX, blank.lastY, field.rectOf);
                }
            }
        }
        DropSpot { id: spot; width: flick.width; height: flick.contentHeight; app: field.app; path: field.app.dir; opens: false; enabled: field.app.writable }
        Item { id: floor; width: flick.width; height: flick.contentHeight }
        Item { id: over; x: field.edge; y: field.headroom; width: flick.width - 2 * field.edge; height: field.aboveH }
        Repeater { model: field.heading ? field.groups : []; delegate: field.heading }

        // enough cards to fill the view and a bit more; slot k handles positions k, k + pool, k + 2·pool…
        readonly property int spare: 300
        readonly property int pool: Math.min(field.flat.length, field.columns * (Math.ceil((height + 2 * spare) / Math.max(1, field.cardH + field.rowGap)) + 1))
        readonly property int first: {
            field.rev;
            const top = contentY - spare - field.cardH, f = field.flat;
            let a = 0, b = f.length;
            while (a < b) { const m = (a + b) >> 1; if (f[m].y < top) a = m + 1; else b = m; }
            return Math.max(0, Math.min(a, f.length - pool));
        }
        Repeater { model: flick.pool; delegate: field.cell }
        onFirstChanged: thumbs.restart()
        onPoolChanged: thumbs.restart()
        Timer { id: thumbs; interval: 200; onTriggered: field.app.listing.askThumbs(field.flat.slice(flick.first, flick.first + flick.pool)) }

        Rectangle {
            readonly property var b: field.app.sel.box
            visible: field.app.sel.boxing
            x: b ? Math.min(b.x0, b.x1) : 0; y: b ? Math.min(b.y0, b.y1) : 0
            width: b ? Math.abs(b.x1 - b.x0) : 0; height: b ? Math.abs(b.y1 - b.y0) : 0
            radius: Theme.angular ? 0 : Math.min(8, width / 2, height / 2)
            color: Theme.fade(field.boxColor, 0.1); border.width: 1; border.color: Theme.fade(field.boxColor, 0.6)
        }
    }
    onRevChanged: thumbs.restart()
    ScrollBar { target: flick; anchors.right: parent.right; anchors.top: flick.top; anchors.bottom: parent.bottom; anchors.margins: 2; anchors.topMargin: field.headroom > 40 ? field.headroom - 8 : 2 }
}
