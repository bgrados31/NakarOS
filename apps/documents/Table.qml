import QtQuick
import Nakar.Parts

// Read-only spreadsheet viewer: row/column headers, formatted cells, frozen rows or columns when requested by the file,
// and selection with its sum. Only visible cells exist, and data is fetched in row chunks.
Item {
    id: table
    required property var app
    readonly property var doc: app.doc
    readonly property var sheets: doc.info && doc.info.sheets || []
    property int sheet: 0
    property bool formulas: false
    property real mag: 1
    property real headroom: 0
    property real footroom: 0
    readonly property var info: sheets[sheet] || null
    readonly property int rows: info ? info.rows : 0
    readonly property int cols: info ? info.cols : 0
    readonly property int frozenR: info && info.frozen ? Math.min(info.frozen[0], 12, rows) : 0
    readonly property int frozenC: info && info.frozen ? Math.min(info.frozen[1], 6, cols) : 0
    readonly property real rowH: Math.round(26 * mag)
    readonly property real headW: Math.round((18 + 9 * String(rows).length) * Math.max(0.8, mag))
    readonly property real headH: Math.round(26 * Math.max(0.8, mag))
    // start offset of each column; the last entry is the total width
    readonly property var xs: { const w = info && info.widths || [], o = [0]; for (let c = 0; c < cols; c++) o.push(o[c] + Math.round(Math.max(24, Math.min(480, (w[c] || 9) * 7.6 + 10)) * mag)); return o; }
    clip: true
    function start(i) { chunks = {}; marks = {}; formulas = false; show(Math.max(0, Math.min(sheets.length - 1, i))); }
    function show(i) { sheet = i; chunks = {}; marks = {}; rev++; flick.contentX = flick.contentY = 0; a = b = { r: 0, c: 0 }; Qt.callLater(need); }
    function setZoom(v) { mag = Math.round(Math.max(0.5, Math.min(2.5, v)) * 10) / 10; }
    onMagChanged: Qt.callLater(need)

    // ── data ──
    readonly property int step: 100
    property var chunks: ({})                    // chunk index -> { row: { col: cell } }
    property var marks: ({})                     // merged cells, keyed by top-left corner
    property int rev: 0
    function need() {
        if (!info || app.mode !== "open") return;
        const first = Math.floor(rowAt(flick.contentY) / step), last = Math.floor(rowAt(flick.contentY + height) / step);
        if (frozenR) fetch(0);
        for (let i = Math.max(0, first - 0); i <= Math.min(Math.floor((rows - 1) / step), last + 1); i++) fetch(i);
    }
    function fetch(i) {
        if (chunks[i] !== undefined) return;
        chunks[i] = null;
        const s = sheet, at = doc.epoch;
        doc.ask("cells", { sheet: s, row: i * step, rows: step }, r => {
            if (s !== sheet || at !== doc.epoch) return;
            if (!r.ok) { delete chunks[i]; return; }
            const m = {};
            (r.cells || []).forEach(c => (m[c.r] = m[c.r] || {})[c.c] = c);
            chunks[i] = m;
            (r.merges || []).forEach(g => marks[g[0] + "," + g[1]] = g);
            // drop distant chunks once many are loaded
            const keys = Object.keys(chunks); if (keys.length > 60) keys.sort((x, y) => Math.abs(y - i) - Math.abs(x - i)).slice(0, 20).forEach(k => delete chunks[k]);
            rev++;
        });
    }
    function cell(r, c) { const k = chunks[Math.floor(r / step)]; return k && k[r] ? k[r][c] || null : null; }
    function textOf(x) { return !x ? "" : formulas && x.formula ? "=" + x.formula : x.text !== undefined ? String(x.text) : ""; }
    readonly property var merged: { rev; return Object.keys(marks).map(k => marks[k]); }
    function mergeAt(r, c) { return merged.find(g => r >= g[0] && r <= g[2] && c >= g[1] && c <= g[3]) || null; }

    // ── medidas ──
    function rowAt(y) { return Math.max(0, Math.min(rows - 1, Math.floor(y / rowH))); }
    function colAt(x) { let p = 0, q = cols - 1; while (p < q) { const m = (p + q + 1) >> 1; if (xs[m] <= x) p = m; else q = m - 1; } return Math.max(0, p); }
    function letter(c) { let s = ""; for (c++; c > 0; c = Math.floor((c - 1) / 26)) s = String.fromCharCode(65 + (c - 1) % 26) + s; return s; }
    function rectOf(r, c, r1, c1) { return Qt.rect(xs[c] || 0, r * rowH, (xs[(c1 === undefined ? c : c1) + 1] || 0) - (xs[c] || 0), ((r1 === undefined ? r : r1) - r + 1) * rowH); }

    // ── selection: from `a` (start) to `b` ──
    property var a: ({ r: 0, c: 0 })
    property var b: ({ r: 0, c: 0 })
    readonly property var zone: ({ r0: Math.min(a.r, b.r), c0: Math.min(a.c, b.c), r1: Math.max(a.r, b.r), c1: Math.max(a.c, b.c) })
    readonly property var cur: { rev; return cell(a.r, a.c); }
    readonly property string place: letter(zone.c0) + (zone.r0 + 1) + (zone.r0 !== zone.r1 || zone.c0 !== zone.c1 ? ":" + letter(zone.c1) + (zone.r1 + 1) : "")
    readonly property bool several: zone.r0 !== zone.r1 || zone.c0 !== zone.c1
    property var stats: null                     // { count, numbers, sum, avg, min, max }
    onZoneChanged: { stats = null; if (several) sum.restart(); }
    Timer { id: sum; interval: 160; onTriggered: { const q = table.zone; table.doc.ask("summary", { sheet: table.sheet, r0: q.r0, c0: q.c0, r1: q.r1, c1: q.c1 }, r => { if (r.ok && q === table.zone) table.stats = r; }); } }
    function pretty(n) { return Number(n).toLocaleString(Qt.locale(), "f", Number.isInteger(n) ? 0 : 2); }
    readonly property string statText: !stats ? "" : stats.numbers ? qsTr("Sum %1   ·   Avg %2   ·   %3").arg(pretty(stats.sum), pretty(stats.avg), Format.plural(stats.count, qsTr("value"), qsTr("values"))) : Format.plural(stats.count, qsTr("value"), qsTr("values"))
    function all() { a = { r: 0, c: 0 }; b = { r: rows - 1, c: cols - 1 }; }
    function copy() { const q = zone; doc.ask("copy", { sheet: sheet, r0: q.r0, c0: q.c0, r1: q.r1, c1: q.c1 }, r => { if (!r.ok) return app.say(r.error || qsTr("Couldn't copy"), true); app.copyText(r.text); app.say(several ? qsTr("Cells copied") : qsTr("Copied")); }); }
    function go(s, r, c) { if (s !== sheet) show(s); a = b = { r: r, c: c }; Qt.callLater(ensure); }
    function ensure() {
        const c = rectOf(b.r, b.c), v = body;
        const fx = xs[frozenC], fy = frozenR * rowH;
        if (b.c >= frozenC) { if (c.x - fx < flick.contentX) flick.contentX = c.x - fx; else if (c.x + c.width > flick.contentX + v.width) flick.contentX = Math.min(c.x - fx, c.x + c.width - v.width); }
        if (b.r >= frozenR) { if (c.y - fy < flick.contentY) flick.contentY = c.y - fy; else if (c.y + c.height > flick.contentY + v.height - footroom) flick.contentY = c.y + c.height - v.height + footroom; }
    }
    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier, shift = mods & Qt.ShiftModifier, page = Math.max(1, Math.floor(body.height / rowH) - 2);
        let r = b.r, c = b.c;
        if (ctrl && k === Qt.Key_PageDown) { if (sheet < sheets.length - 1) show(sheet + 1); return true; }
        if (ctrl && k === Qt.Key_PageUp) { if (sheet > 0) show(sheet - 1); return true; }
        if (k === Qt.Key_Down) r = ctrl ? rows - 1 : r + 1; else if (k === Qt.Key_Up) r = ctrl ? 0 : r - 1;
        else if (k === Qt.Key_Right) c = ctrl ? cols - 1 : c + 1; else if (k === Qt.Key_Left) c = ctrl ? 0 : c - 1;
        else if (k === Qt.Key_PageDown) r += page; else if (k === Qt.Key_PageUp) r -= page;
        else if (k === Qt.Key_Home) { c = 0; if (ctrl) r = 0; } else if (k === Qt.Key_End) { c = cols - 1; if (ctrl) r = rows - 1; }
        else if (k === Qt.Key_Tab) c++; else if (k === Qt.Key_Backtab) c--;
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) { if (doc.query) { doc.nextHit(shift ? -1 : 1); return true; } r++; }
        else return false;
        b = { r: Math.max(0, Math.min(rows - 1, r)), c: Math.max(0, Math.min(cols - 1, c)) };
        if (!shift) a = b;
        ensure();
        return true;
    }
    readonly property var found: { const m = {}; doc.hits.forEach((h, i) => { if (h.sheet === sheet) m[h.row + "," + h.col] = i; }); return m; }

    // ── pane cells: center, plus frozen rows and columns ──
    component Cells: Item {
        id: part
        property int r0: 0                       // row and column bounds
        property int c0: 0
        property int r1: table.rows
        property int c1: table.cols
        property real sx: 0
        property real sy: 0
        readonly property int firstR: Math.max(r0, Math.floor((r0 * table.rowH + sy) / table.rowH))
        readonly property int firstC: Math.max(c0, table.colAt((table.xs[c0] || 0) + sx))
        readonly property int nr: Math.max(0, Math.min(r1 - r0, Math.ceil(height / table.rowH) + 2))
        readonly property int nc: { const end = (table.xs[c0] || 0) + sx + width; let c = firstC; while (c < c1 && table.xs[c] < end) c++; return Math.max(0, c - firstC); }
        property int mostC: 0
        onNcChanged: if (nc > mostC) mostC = nc
        clip: true
        Item {
            x: -part.sx - (table.xs[part.c0] || 0); y: -part.sy - part.r0 * table.rowH
            Repeater {
                model: part.nr
                Item {
                    id: line
                    required property int index
                    readonly property int r: part.firstR + ((index - part.firstR) % part.nr + part.nr) % part.nr
                    visible: r < part.r1
                    y: r * table.rowH; z: 1
                    Repeater {
                        model: Math.max(part.nc, part.mostC)
                        Item {
                            id: one
                            required property int index
                            readonly property int c: part.firstC + index
                            readonly property var d: { table.rev; return visible ? table.cell(line.r, c) : null; }
                            readonly property var hit: table.found[line.r + "," + c]
                            readonly property string t: table.textOf(d)
                            readonly property bool dark: !!d && !!d.fill && Qt.color(d.fill).hslLightness < 0.5
                            visible: index < part.nc && c < part.c1 && line.r < part.r1
                            x: visible ? table.xs[c] : 0; width: visible ? table.xs[c + 1] - table.xs[c] : 0; height: table.rowH; z: t ? 1 : 0
                            Rectangle { anchors.fill: parent; visible: !!one.d && !!one.d.fill || one.hit !== undefined; color: one.hit !== undefined ? (one.hit === table.doc.hit ? "#ccff8a3d" : "#66ffd84a") : one.d && one.d.fill || "transparent" }
                            Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Theme.creamA(0.07) }
                            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.07) }
                            Label { visible: one.t !== ""; d: one.d; text: one.t; onFill: !!one.d && !!one.d.fill; darkFill: one.dark; room: spill(); height: parent.height; cellW: one.width }
                            // overflowing text spills across adjacent empty cells
                            function spill() {
                                if (!d || (d.align && d.align !== "left" && d.align !== "general") || d.kind === "n") return width;
                                let w = width;
                                for (let k = c + 1; k < Math.min(table.cols, c + 12) && !table.textOf(table.cell(line.r, k)); k++) w += table.xs[k + 1] - table.xs[k];
                                return w;
                            }
                        }
                    }
                }
            }
            // merged cells, drawn on top
            Repeater {
                model: table.merged.filter(g => g[2] >= part.firstR && g[0] < Math.min(part.r1, part.firstR + part.nr) && g[3] >= part.firstC && g[1] < Math.min(part.c1, part.firstC + part.nc))
                Rectangle {
                    id: joint
                    required property var modelData
                    readonly property var d: { table.rev; return table.cell(modelData[0], modelData[1]); }
                    readonly property rect at: table.rectOf(modelData[0], modelData[1], modelData[2], modelData[3])
                    x: at.x; y: at.y; width: at.width - 1; height: at.height - 1; z: 2
                    color: d && d.fill || Theme.nav
                    Label { d: joint.d; text: table.textOf(joint.d); onFill: !!joint.d && !!joint.d.fill; darkFill: onFill && Qt.color(joint.d.fill).hslLightness < 0.5; room: joint.width; height: parent.height; cellW: joint.width }
                }
            }
            Rectangle {
                readonly property rect at: table.rectOf(table.zone.r0, table.zone.c0, table.zone.r1, table.zone.c1)
                x: at.x - 1; y: at.y - 1; width: at.width + 1; height: at.height + 1; z: 3
                color: table.several ? Theme.fade(Theme.red, 0.14) : "transparent"; border.width: 2; border.color: Theme.red; radius: Theme.angular ? 0 : 3
            }
        }
    }
    component Label: Text {
        property var d: null
        property bool onFill: false
        property bool darkFill: false
        property real room: 0
        property real cellW: 0
        readonly property bool right_: !!d && (d.align === "right" || ((!d.align || d.align === "general") && (d.kind === "n" || typeof d.raw === "number")))
        // file color, if readable on this background
        readonly property color own: d && d.color ? d.color : "transparent"
        readonly property bool legible: !!d && !!d.color && Math.abs(own.hslLightness - (onFill ? (darkFill ? 0.15 : 0.92) : Theme.dark ? 0.05 : 0.97)) > 0.35
        x: 6 * table.mag; width: Math.max(0, (right_ || (d && d.align === "center") ? cellW : room) - 12 * table.mag)
        verticalAlignment: Text.AlignVCenter; horizontalAlignment: right_ ? Text.AlignRight : d && d.align === "center" ? Text.AlignHCenter : Text.AlignLeft
        elide: Text.ElideRight; textFormat: Text.PlainText; maximumLineCount: 1
        color: legible ? own : onFill ? (darkFill ? "#ffffff" : "#16181c") : Theme.cream
        font.family: Theme.ui; font.pixelSize: Math.max(7, Math.round(13 * table.mag)); font.weight: d && d.b ? 700 : 460; font.italic: !!d && !!d.i; font.features: ({ tnum: 1 })
    }

    Item {
        id: field
        anchors.fill: parent; anchors.topMargin: table.headroom
        Rectangle { anchors.fill: parent; color: Theme.nav }
        readonly property real fx: table.xs[table.frozenC] || 0
        readonly property real fy: table.frozenR * table.rowH
        // scroll position source of truth: the panes follow it
        Flickable {
            id: flick
            x: table.headW + field.fx; y: table.headH + field.fy; width: Math.max(0, parent.width - x); height: Math.max(0, parent.height - y)
            contentWidth: Math.max(width, (table.xs[table.cols] || 0) - field.fx + 60); contentHeight: Math.max(height, table.rows * table.rowH - field.fy + table.footroom + 20)
            boundsBehavior: Flickable.StopAtBounds; acceptedButtons: Qt.NoButton
            onContentYChanged: ask_.restart()
            onHeightChanged: ask_.restart()
            WheelHandler { acceptedModifiers: Qt.ControlModifier; onWheel: ev => table.setZoom(table.mag + (ev.angleDelta.y > 0 ? 0.1 : -0.1)) }
            Timer { id: ask_; interval: 30; onTriggered: table.need() }
        }
        Cells { id: body; anchors.fill: flick; r0: table.frozenR; c0: table.frozenC; sx: flick.contentX; sy: flick.contentY }
        Cells { visible: table.frozenR > 0; x: flick.x; y: table.headH; width: flick.width; height: field.fy; r1: table.frozenR; c0: table.frozenC; sx: flick.contentX }
        Cells { visible: table.frozenC > 0; x: table.headW; y: flick.y; width: field.fx; height: flick.height; r0: table.frozenR; c1: table.frozenC; sy: flick.contentY }
        Cells { visible: table.frozenR > 0 && table.frozenC > 0; x: table.headW; y: table.headH; width: field.fx; height: field.fy; r1: table.frozenR; c1: table.frozenC }
        Rectangle { visible: table.frozenR > 0; x: table.headW; y: flick.y - 1; width: parent.width; height: 1; color: Theme.creamA(0.3) }
        Rectangle { visible: table.frozenC > 0; x: flick.x - 1; y: table.headH; width: 1; height: parent.height; color: Theme.creamA(0.3) }

        // drag-select with the mouse
        MouseArea {
            id: hand
            anchors.fill: parent; acceptedButtons: Qt.LeftButton | Qt.RightButton
            property string from: ""                 // cells | cols | rows
            property real mx: 0
            property real my: 0
            function at(x, y) {
                const cx = x - table.headW, cy = y - table.headH;
                return { c: table.colAt(cx < field.fx ? Math.max(0, cx) : cx + flick.contentX), r: table.rowAt(cy < field.fy ? Math.max(0, cy) : cy + flick.contentY) };
            }
            onPressed: ev => {
                table.app.refocus();
                if (!table.rows) return;
                const p = at(ev.x, ev.y), z = table.zone;
                if (ev.button === Qt.RightButton && p.r >= z.r0 && p.r <= z.r1 && p.c >= z.c0 && p.c <= z.c1) return;
                from = ev.y < table.headH && ev.x < table.headW ? "all" : ev.y < table.headH ? "cols" : ev.x < table.headW ? "rows" : "cells";
                if (from === "all") return table.all();
                const m = from === "cells" ? table.mergeAt(p.r, p.c) : null;
                if (!(ev.modifiers & Qt.ShiftModifier)) table.a = from === "cols" ? { r: 0, c: p.c } : from === "rows" ? { r: p.r, c: 0 } : m ? { r: m[0], c: m[1] } : p;
                extend(p, m);
            }
            function extend(p, m) { table.b = from === "cols" ? { r: table.rows - 1, c: p.c } : from === "rows" ? { r: p.r, c: table.cols - 1 } : m ? { r: m[0], c: m[1] } : p; }
            onPositionChanged: ev => { mx = ev.x; my = ev.y; if (pressedButtons & Qt.LeftButton && from !== "all") extend(at(ev.x, ev.y), null); }
            onReleased: from = ""
            onClicked: ev => { if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); table.app.menu.openAt(p.x, p.y, [{ label: qsTr("Copy"), act: "copy", icon: "copy", key: "Ctrl+C" }, { label: qsTr("Select all"), act: "all", icon: "check", key: "Ctrl+A" }, { sep: true }, { label: qsTr("Show formulas"), act: "formulas", on: table.formulas }]); } }
            onWheel: ev => ev.accepted = false
            Timer {
                interval: 30; repeat: true; running: hand.from === "cells" && hand.pressed
                onTriggered: {
                    const dx = hand.mx > field.width - 20 ? 30 : hand.mx < flick.x && flick.contentX > 0 ? -30 : 0, dy = hand.my > field.height - 20 ? 30 : hand.my < flick.y && flick.contentY > 0 ? -30 : 0;
                    if (!dx && !dy) return;
                    flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, flick.contentX + dx)); flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, flick.contentY + dy));
                    hand.extend(hand.at(hand.mx, hand.my), null);
                }
            }
        }

        // ── column letters and row numbers ──
        component Head: Rectangle {
            property string text: ""
            property bool on: false
            color: on ? Theme.mix(Theme.panel, Theme.red, 0.22) : Theme.panel
            Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Theme.creamA(0.1) }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.1) }
            Text { anchors.centerIn: parent; text: parent.text; color: parent.on ? Theme.cream : Theme.muted; font.family: Theme.ui; font.pixelSize: Math.max(8, Math.round(11.5 * table.mag)); font.weight: parent.on ? 680 : 520; font.features: ({ tnum: 1 }) }
        }
        component Letters: Item {
            id: letters
            property int c0: 0
            property int c1: table.cols
            property real sx: 0
            readonly property int first: Math.max(c0, table.colAt((table.xs[c0] || 0) + sx))
            readonly property int n: { const end = (table.xs[c0] || 0) + sx + width; let c = first; while (c < c1 && table.xs[c] < end) c++; return Math.max(0, c - first); }
            height: table.headH; clip: true
            Repeater { model: letters.n; Head { required property int index; readonly property int c: letters.first + index; x: (table.xs[c] || 0) - (table.xs[letters.c0] || 0) - letters.sx; width: (table.xs[c + 1] || 0) - (table.xs[c] || 0); height: table.headH; text: table.letter(c); on: c >= table.zone.c0 && c <= table.zone.c1 } }
        }
        component Numbers: Item {
            id: numbers
            property int r0: 0
            property int r1: table.rows
            property real sy: 0
            readonly property int first: r0 + Math.floor(sy / table.rowH)
            width: table.headW; clip: true
            Repeater { model: Math.max(0, Math.min(numbers.r1 - numbers.r0, Math.ceil(numbers.height / table.rowH) + 1)); Head { required property int index; readonly property int r: numbers.first + index; visible: r < numbers.r1; y: (r - numbers.r0) * table.rowH - numbers.sy; width: table.headW; height: table.rowH; text: r + 1; on: r >= table.zone.r0 && r <= table.zone.r1 } }
        }
        Letters { x: flick.x; width: flick.width; c0: table.frozenC; sx: flick.contentX }
        Letters { visible: table.frozenC > 0; x: table.headW; width: field.fx; c1: table.frozenC }
        Numbers { y: flick.y; height: flick.height; r0: table.frozenR; sy: flick.contentY }
        Numbers { visible: table.frozenR > 0; y: table.headH; height: field.fy; r1: table.frozenR }
        Head { width: table.headW; height: table.headH }
        ScrollBar { target: flick; anchors.right: parent.right; anchors.top: parent.top; anchors.topMargin: table.headH + 2; anchors.bottom: parent.bottom; anchors.bottomMargin: 2 }
        // bottom horizontal scrollbar
        Rectangle {
            visible: flick.contentWidth > flick.width + 1
            readonly property real k: flick.width / flick.contentWidth
            x: flick.x + flick.contentX * k; y: parent.height - table.footroom - 8; width: Math.max(30, flick.width * k); height: 5; radius: 2.5; color: Theme.creamA(sway.containsMouse || sway.pressed ? 0.5 : 0.24)
            MouseArea { id: sway; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; property real g: 0; onPressed: ev => g = ev.x; onPositionChanged: ev => { if (pressed) flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, flick.contentX + (ev.x - g) / parent.k)); } }
        }
    }
    Text { visible: !!table.info && table.rows === 0; anchors.centerIn: parent; text: qsTr("This sheet is empty"); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 15 }
}
