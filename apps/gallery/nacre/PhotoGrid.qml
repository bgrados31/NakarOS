import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Photos in aspect-preserving rows grouped by date. Only visible rows exist, so it handles ten thousand cleanly.
// On the right, the timeline scrubber: drag to jump to another date.
Item {
    id: grid
    required property var lib
    required property var win
    property var items: []
    property bool dated: true            // with date headers
    property real topInset: Theme.under
    property real bottomInset: 30
    property Component header: null      // content above the photos
    property var picked: ({})
    readonly property int pickedCount: Object.keys(picked).length
    property int cursor: -1
    property int anchor: -1
    signal opened(var it)
    signal menuAsked(var it, real x, real y)

    // five sizes: from whole years to a few per row
    readonly property int zoom: Math.max(0, Math.min(4, win.prefs.zoom))
    readonly property real rowH: [84, 132, 190, 262, 360][zoom] * (width < 600 ? 0.72 : 1)
    readonly property string by: ["year", "month", "month", "day", "day"][zoom]
    readonly property real gap: zoom === 0 ? 3 : 6
    readonly property real side: Theme.rim
    readonly property bool timeline: dated && width >= 480 && height >= 320 && items.length > 40
    readonly property real room: Math.max(100, width - 2 * side)
    function zoomBy(d) { win.prefs.zoom = Math.max(0, Math.min(4, zoom + d)); }

    // ── rows ──
    property var rows: []                // { y, h, heads: [{ x, w, title, n, from }] } or { y, h, cells: [{ i, x, w }] }
    property real total: 0
    property int pool: 0
    readonly property real headH: head.item ? head.item.implicitHeight : 0
    function build() {
        const out = [], W = room, G = gap, H = rowH;
        const parts = dated ? lib.sections(items, by) : [{title: "", from: 0, n: items.length}];
        let y = 0;
        const shape = it => zoom === 0 || !it.w || !it.h ? 1 : Math.max(0.5, Math.min(2.4, it.w / it.h));
        // a month with few photos does not take a whole row: ones that fit sit side by side
        const S = 26, least = Math.min(W, by === "day" ? 190 : 230);
        const wide = s => { let w = -G; for (let i = s.from; i < s.from + s.n; i++) { w += shape(items[i]) * H + G; if (w > W * 0.6) return 0; } return Math.max(w, least); };
        for (let k = 0; k < parts.length; k++) {
            const s = parts[k];
            const band = [s];
            if (s.title) {
                let used = wide(s);
                while (used && k + 1 < parts.length) { const w = wide(parts[k + 1]); if (!w || used + S + w > W) break; used += S + w; band.push(parts[++k]); }
                let x = 0;
                const heads = band.map(p => { const w = band.length > 1 ? wide(p) : W, h = {x: x, w: w, title: p.title, n: p.n, from: p.from}; x += w + S; return h; });
                out.push({y: y, h: 38, heads: heads, from: s.from, time: s.time}); y += 38;
                if (band.length > 1) {
                    const cells = [];
                    band.forEach((p, j) => { let at = heads[j].x; for (let i = p.from; i < p.from + p.n; i++) { const w = shape(items[i]) * H; cells.push({i: i, x: at, w: w}); at += w + G; } });
                    out.push({y: y, h: H, cells: cells, time: s.time});
                    y += H + G + (zoom === 0 ? 12 : 24) - G;
                    continue;
                }
            }
            let cells = [], sum = 0;
            const flush = last => {
                if (!cells.length) return;
                const h = Math.min(last ? H : H * 1.6, (W - G * (cells.length - 1)) / sum);
                let x = 0;
                for (const c of cells) { c.x = x; c.w = c.a * h; x += c.w + G; }
                out.push({y: y, h: h, cells: cells, time: items[cells[0].i].time});
                y += h + G;
                cells = []; sum = 0;
            };
            for (let i = s.from; i < s.from + s.n; i++) {
                const a = shape(items[i]);
                cells.push({i: i, a: a, x: 0, w: 0}); sum += a;
                if (sum * H + G * (cells.length - 1) >= W) flush(false);
            }
            flush(true);
            y += (zoom === 0 ? 12 : 24) - G;
        }
        rows = out; total = y;
        // enough rows to fill the view using the shortest height; never removed
        pool = Math.max(pool, Math.min(out.length, Math.ceil((height + 500) / Math.max(40, H * 0.55)) + 4));
    }
    onItemsChanged: { const alive = {}; for (const p in picked) if (lib.byPath[p]) alive[p] = true; if (Object.keys(alive).length !== pickedCount) picked = alive; if (cursor >= items.length) cursor = items.length - 1; later.restart(); }
    onRoomChanged: later.restart()
    onRowHChanged: keepPlace()
    onHeightChanged: later.restart()
    // on resize, what was at the top stays at the top
    function keepPlace() {
        const r = rows[firstRow], i = r ? (r.cells ? r.cells[0].i : r.from) : 0;
        build();
        const k = rows.findIndex(r => r.cells && r.cells[r.cells.length - 1].i >= i);
        if (k > 1) flick.contentY = Math.max(0, Math.min(maxY, headH + rows[k].y - 60));
    }
    Timer { id: later; interval: 0; onTriggered: grid.build() }
    readonly property real maxY: Math.max(0, flick.contentHeight - flick.height)
    function rowAt(y) { let a = 0, b = rows.length - 1; while (a < b) { const m = (a + b + 1) >> 1; if (rows[m].y <= y) a = m; else b = m - 1; } return Math.max(0, a); }
    readonly property int firstRow: rows.length ? rowAt(flick.contentY - headH - 200) : 0
    readonly property string here: {
        if (!rows.length || !dated) return "";
        const r = rows[rowAt(Math.max(0, flick.contentY - headH + 40))];
        return r ? (by === "year" ? String(new Date(r.time).getFullYear()) : lib.monthName(r.time)) : "";
    }
    function toTop() { flick.contentY = 0; }
    function showItem(i) {
        const r = rows.find(r => r.cells && r.cells[r.cells.length - 1].i >= i);
        if (!r) return;
        const y = headH + r.y;
        if (y < flick.contentY) flick.contentY = Math.max(0, y - 20);
        else if (y + r.h > flick.contentY + flick.height - topInset - bottomInset) flick.contentY = Math.min(maxY, y + r.h - flick.height + topInset + bottomInset + 20);
    }

    // ── elegir ──
    function toggle(i, range) {
        const m = Object.assign({}, picked);
        if (range && anchor >= 0) for (let k = Math.min(anchor, i); k <= Math.max(anchor, i); k++) m[items[k].path] = true;
        else { const p = items[i].path; if (m[p]) delete m[p]; else m[p] = true; anchor = i; }
        cursor = i; picked = m;
    }
    function pickAll() { const m = {}; for (const it of items) m[it.path] = true; picked = m; }
    function pickSection(r) {
        const list = items.slice(r.from, r.from + r.n), all = list.every(it => picked[it.path]), m = Object.assign({}, picked);
        for (const it of list) if (all) delete m[it.path]; else m[it.path] = true;
        picked = m;
    }
    function clearPick() { picked = ({}); anchor = -1; }
    function move(dx, dy) {
        if (!items.length) return;
        if (cursor < 0) { const r = rows.slice(firstRow).find(r => r.cells && r.y + headH >= flick.contentY); cursor = r ? r.cells[0].i : 0; return; }
        if (dx) cursor = Math.max(0, Math.min(items.length - 1, cursor + dx));
        else {
            const at = rows.findIndex(r => r.cells && r.cells.some(c => c.i === cursor)), c = rows[at].cells.find(c => c.i === cursor), mid = c.x + c.w / 2;
            let k = at + dy;
            while (rows[k] && !rows[k].cells) k += dy;
            if (rows[k]) cursor = rows[k].cells.reduce((best, c) => Math.abs(c.x + c.w / 2 - mid) < Math.abs(best.x + best.w / 2 - mid) ? c : best).i;
        }
        showItem(cursor);
    }
    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier;
        if (ctrl && k === Qt.Key_A) pickAll();
        else if (k === Qt.Key_Escape && pickedCount) clearPick();
        else if (k === Qt.Key_Left) move(-1, 0);
        else if (k === Qt.Key_Right) move(1, 0);
        else if (k === Qt.Key_Up) move(0, -1);
        else if (k === Qt.Key_Down) move(0, 1);
        else if (k === Qt.Key_PageDown) flick.contentY = Math.min(maxY, flick.contentY + flick.height - 120);
        else if (k === Qt.Key_PageUp) flick.contentY = Math.max(0, flick.contentY - flick.height + 120);
        else if (k === Qt.Key_Home) toTop();
        else if (k === Qt.Key_End) flick.contentY = maxY;
        else if (k === Qt.Key_Space && cursor >= 0) toggle(cursor, !!(mods & Qt.ShiftModifier));
        else if ((k === Qt.Key_Return || k === Qt.Key_Enter) && cursor >= 0) opened(items[cursor]);
        else if (k === Qt.Key_Plus || k === Qt.Key_Equal) zoomBy(1);
        else if (k === Qt.Key_Minus) zoomBy(-1);
        else return false;
        return true;
    }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: grid.topInset + grid.headH + grid.total + grid.bottomInset
        boundsBehavior: Flickable.StopAtBounds
        // scroll handled by WheelHandler: Ctrl+wheel changes size
        Loader { id: head; x: grid.side; y: grid.topInset; width: grid.room; sourceComponent: grid.header }
        Item {
            x: grid.side; y: grid.topInset + grid.headH; width: grid.room; height: grid.total
            Repeater {
                // recycled rows: row k displays the k-th visible row
                model: grid.pool
                Item {
                    id: slot
                    required property int index
                    readonly property int at: grid.firstRow + ((index - grid.firstRow) % grid.pool + grid.pool) % grid.pool
                    readonly property var row: grid.rows[at] || null
                    visible: !!row
                    y: row ? row.y : 0; width: grid.room; height: row ? row.h : 0
                    Repeater {
                        model: slot.row && slot.row.heads ? slot.row.heads : []
                        Item {
                            id: head_
                            objectName: "row"
                            required property var modelData
                            x: modelData.x; width: modelData.w; height: slot.height
                            readonly property bool offer: over.hovered || grid.pickedCount > 0
                            HoverHandler { id: over }
                            Say { id: name; height: 26; verticalAlignment: Text.AlignVCenter; width: Math.min(implicitWidth, parent.width - (head_.offer ? (parent.width < 300 ? 66 : 100) : 30)); title: true; size: 18; text: head_.modelData.title }
                            Say { anchors.left: name.right; anchors.leftMargin: 10; anchors.baseline: name.baseline; quiet: true; size: 13; text: head_.modelData.n }
                            RoundButton { visible: head_.offer; anchors.right: parent.right; y: -2; label: head_.width < 300 ? "" : qsTr("Choose"); icon: head_.width < 300 ? "check" : ""; tip: qsTr("Choose"); size: 30; onClicked: grid.pickSection(head_.modelData) }
                        }
                    }
                    Repeater {
                        model: slot.row && slot.row.cells ? slot.row.cells : []
                        PhotoCell {
                            objectName: "row"
                            required property var modelData
                            lib: grid.lib
                            it: grid.items[modelData.i] || null
                            x: modelData.x; width: modelData.w; height: slot.height
                            picked: !!it && !!grid.picked[it.path]
                            picking: grid.pickedCount > 0
                            ring: grid.cursor === modelData.i
                            fav: !!it && grid.win.isFav(it.path)
                            onOpened: grid.opened(it)
                            onToggled: range => grid.toggle(modelData.i, range)
                            onMenu: (mx, my) => { const p = mapToItem(grid, mx, my); grid.menuAsked(it, p.x, p.y); }
                        }
                    }
                }
            }
        }
        WheelHandler {
            acceptedModifiers: Qt.ControlModifier
            property real turned: 0
            onWheel: ev => { turned += ev.angleDelta.y; if (Math.abs(turned) >= 120) { grid.zoomBy(turned > 0 ? 1 : -1); turned = 0; } }
        }
    }
    // ── timeline ──
    Item {
        id: line
        visible: grid.timeline && grid.maxY > 0
        anchors.right: parent.right
        y: grid.topInset; width: live ? 56 : Theme.rim; height: grid.height - y - 26
        readonly property bool live: drag.containsMouse || drag.pressed
        readonly property var years: {
            const out = [];
            let last = null, lastY = -99;
            for (const r of grid.rows) {
                const y = new Date(r.time).getFullYear();
                if (y === last) continue;
                last = y;
                const at = r.y / Math.max(1, grid.total) * line.height;
                if (at - lastY >= 24) { out.push({y: at, text: y}); lastY = at; }
            }
            return out;
        }
        Glass { visible: line.live; anchors.fill: parent; anchors.rightMargin: 2; anchors.topMargin: -8; anchors.bottomMargin: -8; radius: 18; color: Theme.panel; tint: 0.94 }
        Rectangle { anchors.right: parent.right; anchors.rightMargin: line.live ? 9 : 6; width: 3; radius: 1.5; height: parent.height; color: Theme.creamA(line.live ? 0.14 : 0.06) }
        Repeater {
            model: line.years
            Say { required property var modelData; anchors.right: parent.right; anchors.rightMargin: 20; y: modelData.y - 8; text: modelData.text; size: 11; strong: 620; quiet: true; visible: line.live; opacity: line.live ? 1 : 0.55 }
        }
        Rectangle {
            id: knob
            anchors.right: parent.right; anchors.rightMargin: line.live ? 5 : 4
            width: line.live ? 11 : 7; height: 34; radius: width / 2; color: Theme.red
            y: Math.max(0, Math.min(1, flick.contentY / Math.max(1, grid.maxY))) * (line.height - height)
            Behavior on width { NumberAnimation { duration: 120 } }
        }
        MouseArea {
            id: drag
            anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: Qt.PointingHandCursor
            function to(y) { flick.contentY = Math.max(0, Math.min(1, (y - 17) / Math.max(1, height - 34))) * grid.maxY; }
            onPressed: m => to(m.y)
            onPositionChanged: m => { if (pressed) to(m.y); }
        }
        Item {
            visible: line.live && grid.here !== ""
            anchors.right: parent.right; anchors.rightMargin: 62; y: knob.y - 1; width: tag.implicitWidth + 28; height: 36
            Glass { anchors.fill: parent; color: Theme.panel; tint: 0.96 }
            Say { id: tag; anchors.centerIn: parent; text: grid.here; strong: 640 }
        }
    }
}
