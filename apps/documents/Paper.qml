import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// Pages in sequence: scroll, zoom toward the cursor, select text, and use tools on top. Shared by both faces; each
// specifies how much room to leave for its islands (headroom, footroom, leftRoom, rightRoom). Only visible pages exist.
// place: { row, f, vy }: which point of the document sits at which viewport height. Stays pinned on resize.
Item {
    id: paper
    required property var app
    readonly property var doc: app.doc
    readonly property var tool: app.tool
    property real headroom: 20
    property real footroom: 20
    property real leftRoom: 0
    property real rightRoom: 0
    property real gap: 16
    readonly property alias view: flick
    readonly property real dpr: Screen.devicePixelRatio
    clip: true

    // ── medidas ─────────────────────────────────────────────────────────────
    property string fit: "auto"                  // auto | width | page | free
    property real free: 1.33                     // screen points per page point
    property bool pairs: false
    property bool cover: false                   // two-up spread, with the cover alone
    readonly property var rows: {
        const s = doc.sizes, out = [];
        let y = 0;
        for (let i = 0; i < s.length;) {
            const two = pairs && !(cover && i === 0) && i + 1 < s.length, b = two ? s[i + 1] : null;
            const r = { a: i, b: two ? i + 1 : -1, w: s[i][0] + (b ? b[0] : 0), h: Math.max(s[i][1], b ? b[1] : 0), y: y };
            out.push(r); y += r.h; i += two ? 2 : 1;
        }
        return out;
    }
    readonly property real widest: rows.reduce((m, r) => Math.max(m, r.w), 1)
    readonly property real tallest: rows.reduce((m, r) => Math.max(m, r.h), 1)
    readonly property real room: Math.max(60, width - leftRoom - rightRoom - (width < 520 ? 16 : 40) - (pairs ? 8 : 0))
    readonly property real byWidth: room / widest
    readonly property real byPage: Math.min(byWidth, Math.max(60, height - headroom - footroom) / tallest)
    readonly property real scale_: Math.max(0.05, Math.min(12, fit === "width" ? byWidth : fit === "page" ? byPage : fit === "free" ? free : Math.min(byWidth, 1.72)))
    readonly property int percent: Math.round(scale_ / 96 * 72 * 100)
    function rowTop(i) { return headroom + rows[i].y * scale_ + gap * i; }
    readonly property real contentH: rows.length ? headroom + (rows[rows.length - 1].y + rows[rows.length - 1].h) * scale_ + gap * (rows.length - 1) + footroom : height
    readonly property real contentW: Math.max(width, widest * scale_ + (pairs ? 8 : 0) + leftRoom + rightRoom + 24)
    readonly property real axis: leftRoom + (contentW - leftRoom - rightRoom) / 2      // center of the pages
    function rowAt(y) {
        let a = 0, b = rows.length - 1;
        while (a < b) { const m = (a + b + 1) >> 1; if (rowTop(m) - gap / 2 <= y) a = m; else b = m - 1; }
        return a;
    }
    function rowOf(p) { let a = 0, b = rows.length - 1; while (a < b) { const m = (a + b + 1) >> 1; if (rows[m].a <= p) a = m; else b = m - 1; } return a; }
    function rectOf(p) {
        const i = rowOf(p), r = rows[i], s = doc.sizes[p];
        if (!r || !s) return Qt.rect(0, 0, 0, 0);
        const w = s[0] * scale_, h = s[1] * scale_;
        const total = r.w * scale_ + (r.b >= 0 ? 8 : 0), x = axis - total / 2 + (p === r.b ? total - w : 0);
        return Qt.rect(x, rowTop(i) + (r.h * scale_ - h) / 2, w, h);
    }
    // page point under a content point; with `near`, the closest page
    function spot(x, y, near) {
        if (!rows.length) return null;
        const r = rows[rowAt(y)];
        let p = r.a, c = rectOf(p);
        if (r.b >= 0) { const d = rectOf(r.b); if (x > (c.x + c.width + d.x) / 2) { p = r.b; c = d; } }
        const px = (x - c.x) / c.width, py = (y - c.y) / c.height;
        if (!near && (px < 0 || px > 1 || py < 0 || py > 1)) return null;
        return { page: p, x: px, y: py };
    }

    // ── position ────────────────────────────────────────────────────────────
    property var place: ({ row: 0, f: 0, vy: 0 })
    property bool settling: false
    readonly property int row: { flick.contentY; return rows.length ? rowAt(flick.contentY + headroom + (height - headroom) * 0.3) : 0; }
    readonly property int page: rows.length ? rows[Math.min(row, rows.length - 1)].a : 0
    readonly property bool atEnd: flick.contentY >= flick.contentHeight - flick.height - 4
    function note(vy) {
        if (!rows.length || settling) return;
        const y = flick.contentY + vy, i = rowAt(y);
        place = { row: i, f: (y - rowTop(i)) / (rows[i].h * scale_), vy: vy };
    }
    function settle() {
        if (!rows.length) return;
        settling = true;
        const i = Math.min(place.row, rows.length - 1);
        flick.contentY = clampY(rowTop(i) + place.f * rows[i].h * scale_ - place.vy);
        settling = false;
    }
    function clampY(y) { return Math.max(0, Math.min(contentH - flick.height, y)); }
    onScale_Changed: { settle(); }
    onRowsChanged: Qt.callLater(settle)
    onHeadroomChanged: Qt.callLater(settle)
    function goTo(p, y, calm) {
        if (!rows.length) return;
        p = Math.max(0, Math.min(doc.pages - 1, p));
        const c = rectOf(p), to = clampY(y > 0 ? c.y + y * c.height - headroom - 40 : c.y - headroom);
        if (calm && !Theme.plain && Math.abs(to - flick.contentY) < height * 2.5) { slide.to = to; slide.restart(); }
        else { slide.stop(); flick.contentY = to; }
        if (fit === "free" && flick.contentWidth > flick.width) flick.contentX = Math.max(0, (contentW - flick.width) / 2);
    }
    property int heading: -1                     // target row of an ongoing jump: rapid presses do not fall short
    function turnPage(d) { const i = Math.max(0, Math.min(rows.length - 1, (slide.running && heading >= 0 ? heading : row) + d)); goTo(rows[i].a, 0, true); heading = i; }
    function scrollBy(d) { heading = -1; const to = clampY((slide.running ? slide.to : flick.contentY) + d); slide.stop(); if (Theme.plain) flick.contentY = to; else { slide.to = to; slide.restart(); } }
    function jump(to) { slide.stop(); flick.contentY = clampY(to); }
    NumberAnimation { id: slide; target: flick; property: "contentY"; duration: 220; easing.type: Easing.OutCubic; onStopped: paper.note(paper.headroom) }
    // scroll a page box into view
    function reveal(p, box) {
        const c = rectOf(p), y = c.y + box[1] * c.height, x = c.x + box[0] * c.width;
        if (y < flick.contentY + headroom + 10 || y + box[3] * c.height > flick.contentY + height - footroom - 10) goTo(p, Math.max(0.0001, box[1] - 0.12), true);
        if (x < flick.contentX || x > flick.contentX + width) flick.contentX = Math.max(0, Math.min(contentW - width, x - width / 2));
    }

    // ── ampliar ─────────────────────────────────────────────────────────────
    function zoomTo(s, at) {
        const vx = at ? at.x : (width + leftRoom - rightRoom) / 2, vy = at ? at.y : height / 2, was = scale_;
        s = Math.max(0.08, Math.min(10, s));
        slide.stop();
        note(vy);
        const dx = (flick.contentX + vx - axis) / was;
        free = s; fit = "free";
        settle();
        flick.contentX = Math.max(0, Math.min(contentW - width, axis + dx * scale_ - vx));
        keep.restart();
    }
    readonly property var steps: [0.25, 0.33, 0.5, 0.67, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6]
    function zoomBy(d, at) {
        const now = percent / 100;
        let to = d > 0 ? steps.find(s => s > now + 0.01) : steps.slice().reverse().find(s => s < now - 0.01);
        if (to) zoomTo(to * 96 / 72, at);
    }
    function setFit(f) { note(headroom); fit = f; settle(); if (contentW <= width + 1) flick.contentX = 0; keep.restart(); }
    Timer { id: keep; interval: 60; onTriggered: paper.note(paper.headroom) }

    // ── selected text: from gap a to b, possibly across pages ──
    property var sel: null                       // { a: { page, i }, b: { page, i } }, in order
    property var grip: null                      // where selection started
    readonly property bool hasSel: !!sel && (sel.a.page !== sel.b.page || sel.a.i !== sel.b.i)
    function select(a, b) {
        const flip = b.page < a.page || (b.page === a.page && b.i < a.i);
        sel = flip ? { a: b, b: a } : { a: a, b: b };
        for (let p = sel.a.page; p <= Math.min(sel.b.page, sel.a.page + 30); p++) doc.wantText(p);
    }
    function clearSel() { sel = null; grip = null; }
    function rangeOn(p) {
        if (!hasSel || p < sel.a.page || p > sel.b.page) return null;
        const t = doc.texts[p];
        return t ? [p === sel.a.page ? sel.a.i : 0, p === sel.b.page ? sel.b.i : t.text.length] : null;
    }
    function selText() {
        if (!hasSel) return "";
        const out = [];
        for (let p = sel.a.page; p <= sel.b.page; p++) { const r = rangeOn(p); if (r) out.push(doc.texts[p].text.slice(r[0], r[1])); }
        return out.join("\n").replace(/\r\n?/g, "\n").replace(/\n{3,}/g, "\n\n").trim();
    }
    function selBoxes() { const out = []; if (hasSel) for (let p = sel.a.page; p <= sel.b.page; p++) { const r = rangeOn(p), b = r ? doc.boxesOf(p, r[0], r[1]) : []; if (b.length) out.push({ page: p, boxes: b }); } return out; }
    function selectPage(p) { doc.wantText(p); const t = doc.texts[p]; if (t) sel = { a: { page: p, i: 0 }, b: { page: p, i: t.text.length } }; }
    // selection bounds in the view, for positioning its floating bar
    property int textRev: 0
    Connections { target: paper.doc; function onTextReady() { paper.textRev++; } function onEpochChanged() { paper.clearSel(); paper.held = null; } }
    readonly property var selRect: {
        textRev; flick.contentY; flick.contentX; scale_;
        if (!hasSel || dragging) return null;
        let r = null;
        for (const g of selBoxes()) {
            const c = rectOf(g.page);
            for (const b of g.boxes) {
                const x0 = c.x + b[0] * c.width - flick.contentX, y0 = c.y + b[1] * c.height - flick.contentY, x1 = x0 + b[2] * c.width, y1 = y0 + b[3] * c.height;
                if (y1 < 0 || y0 > height) continue;
                r = r ? { x0: Math.min(r.x0, x0), y0: Math.min(r.y0, y0), x1: Math.max(r.x1, x1), y1: Math.max(r.y1, y1) } : { x0: x0, y0: y0, x1: x1, y1: y1 };
            }
        }
        return r ? Qt.rect(r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0) : null;
    }

    // ── selected mark: move, recolor, edit text, or remove ──
    property var held: null                      // its id
    readonly property var heldNote: held ? doc.notes.find(n => n.id === held) || null : null
    readonly property var heldRect: { flick.contentY; flick.contentX; const n = heldNote; if (!n || !n.box) return null; const c = rectOf(n.page), b = shift ? shift : n.box; return Qt.rect(c.x + b[0] * c.width - flick.contentX, c.y + b[1] * c.height - flick.contentY, b[2] * c.width, b[3] * c.height); }
    property var shift: null                     // bounding box while dragging
    readonly property bool movable: !!heldNote && ["highlight", "underline", "strike", "squiggly", "link"].indexOf(heldNote.type) < 0
    property bool dragging: false
    property bool panning: false

    // ── currently being drawn ──
    property var stroke: []                      // content coordinates
    property var from: null

    Flickable {
        id: flick
        readonly property Item host: paper
        anchors.fill: parent
        contentWidth: paper.contentW; contentHeight: Math.max(height, paper.contentH)
        boundsBehavior: Flickable.StopAtBounds
        acceptedButtons: Qt.NoButton             // mouse selects text; wheel, touch, and middle button scroll
        onContentYChanged: if (!slide.running && !paper.settling) paper.note(paper.headroom)
        WheelHandler { acceptedModifiers: Qt.ControlModifier; onWheel: ev => { const p = Qt.point(ev.x, ev.y); if (Math.abs(ev.angleDelta.y) >= 120) paper.zoomBy(ev.angleDelta.y, p); else paper.zoomTo(paper.scale_ * Math.exp(ev.angleDelta.y / 900), p); } }

        MouseArea {
            id: hand
            width: flick.contentWidth; height: flick.contentHeight
            acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            hoverEnabled: true; preventStealing: true
            property var over: null              // what is underneath: link or mark
            property bool onText: false
            property real grabX: 0
            property real grabY: 0
            property int clicks: 0
            property var word: null
            property bool moved: false
            readonly property string t: paper.tool.name
            cursorShape: paper.panning ? Qt.ClosedHandCursor : t && ["mark", "under", "strike"].indexOf(t) < 0 ? (t === "erase" ? Qt.PointingHandCursor : Qt.CrossCursor)
                : over ? (over.note && paper.held === over.note.id && paper.movable ? Qt.SizeAllCursor : Qt.PointingHandCursor) : onText ? Qt.IBeamCursor : Qt.ArrowCursor
            Timer { id: again; interval: Qt.styleHints.mouseDoubleClickInterval; onTriggered: hand.clicks = 0 }
            function look(x, y) {
                const s = paper.spot(x, y);
                let o = null;
                onText = false;
                if (s && (!t || t === "erase")) {
                    const n = paper.doc.noteAt(s.page, s.x, s.y), l = n ? null : paper.doc.linkAt(s.page, s.x, s.y);
                    if (n) o = { note: n }; else if (l && !t) o = { link: l };
                }
                if (s && !o && (!t || ["mark", "under", "strike"].indexOf(t) >= 0)) onText = paper.doc.charAt(s.page, s.x, s.y, false) >= 0;
                over = o;
            }
            onPressed: ev => {
                paper.app.refocus();
                slide.stop();
                const near = Math.abs(ev.x - grabX) + Math.abs(ev.y - grabY) < 8;
                moved = false; grabX = ev.x; grabY = ev.y;
                look(ev.x, ev.y);
                if (ev.button === Qt.MiddleButton) { paper.panning = true; return; }
                if (ev.button === Qt.RightButton) return;
                const s = paper.spot(ev.x, ev.y, true);
                if (!s) return;
                if (["pen", "brush", "rect", "ellipse", "line", "arrow"].indexOf(t) >= 0) { paper.from = paper.spot(ev.x, ev.y); if (paper.from) paper.stroke = [Qt.point(ev.x, ev.y)]; return; }
                if (["note", "text", "sign", "erase", "image"].indexOf(t) >= 0) return;
                if (over && over.note) { paper.held = over.note.id; paper.clearSel(); return; }
                paper.held = null;
                if (over && over.link) { paper.clearSel(); return; }
                clicks = again.running && near ? clicks + 1 : 1; again.restart();
                const i = paper.doc.charAt(s.page, s.x, s.y, true);
                if (i < 0) { paper.clearSel(); return; }
                if ((ev.modifiers & Qt.ShiftModifier) && paper.grip) return paper.select(paper.grip, { page: s.page, i: i });
                word = clicks === 2 ? paper.doc.wordAt(s.page, i) : clicks >= 3 ? paper.doc.lineAt(s.page, i) : null;
                paper.grip = { page: s.page, i: word ? word[0] : i };
                paper.sel = null;
                if (word) paper.select(paper.grip, { page: s.page, i: word[1] });
                paper.dragging = true;
            }
            onPositionChanged: ev => {
                if (!pressed) return look(ev.x, ev.y);
                if (paper.panning) { flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, flick.contentX - (ev.x - grabX))); flick.contentY = paper.clampY(flick.contentY - (ev.y - grabY)); return; }
                if (!moved && Math.abs(ev.x - grabX) + Math.abs(ev.y - grabY) < 4) return;
                moved = true;
                if (paper.from) {
                    const c = paper.rectOf(paper.from.page), x = Math.max(c.x, Math.min(c.x + c.width, ev.x)), y = Math.max(c.y, Math.min(c.y + c.height, ev.y));
                    if (t === "pen" || t === "brush") paper.stroke = paper.stroke.concat([Qt.point(x, y)]);
                    else { let q = Qt.point(x, y), a = paper.stroke[0]; if (ev.modifiers & Qt.ShiftModifier) q = paper.straight(a, q, t); paper.stroke = [a, q]; }
                    return;
                }
                if (over && over.note && paper.held && paper.movable && !t) {
                    const n = paper.heldNote, c = paper.rectOf(n.page), b = n.box;
                    paper.shift = [Math.max(0, Math.min(1 - b[2], b[0] + (ev.x - grabX) / c.width)), Math.max(0, Math.min(1 - b[3], b[1] + (ev.y - grabY) / c.height)), b[2], b[3]];
                    return;
                }
                if (paper.dragging && paper.grip) { lastX = ev.x; lastY = ev.y; extend(); }
            }
            property real lastX: 0
            property real lastY: 0
            function extend() {
                const s = paper.spot(lastX, lastY, true); if (!s) return;
                const i = paper.doc.charAt(s.page, s.x, s.y, true); if (i < 0) return;
                if (word) { const w = clicks === 2 ? paper.doc.wordAt(s.page, i) : paper.doc.lineAt(s.page, i), back = s.page < paper.grip.page || (s.page === paper.grip.page && i < word[0]);
                    return paper.select(back ? { page: paper.grip.page, i: word[1] } : { page: paper.grip.page, i: word[0] }, { page: s.page, i: back ? w[0] : w[1] }); }
                paper.select(paper.grip, { page: s.page, i: i });
            }
            // near an edge the page auto-scrolls
            Timer {
                interval: 16; repeat: true; running: paper.dragging && hand.moved
                onTriggered: {
                    const v = hand.lastY - flick.contentY, d = v < 30 ? -(30 - v) / 3 : v > flick.height - 30 ? (v - flick.height + 30) / 3 : 0, was = flick.contentY;
                    if (!d) return;
                    flick.contentY = paper.clampY(was + Math.max(-24, Math.min(24, d)));
                    hand.lastY += flick.contentY - was; hand.extend();
                }
            }
            onReleased: ev => {
                const s = paper.spot(ev.x, ev.y);
                if (paper.panning) { paper.panning = false; return; }
                if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); if (over && over.note) paper.held = over.note.id; return paper.app.menu.openAt(p.x, p.y, paper.app.pageMenu(s, over)); }
                if (paper.from) { const f = paper.from, pts = paper.stroke; paper.from = null; if (moved) paper.app.draw.finish(f.page, pts, paper.rectOf(f.page)); paper.stroke = []; return; }
                if (paper.shift) { const b = paper.shift, id = paper.held; paper.doc.change([{ op: "relocate", id: id, box: b }], () => paper.shift = null); return; }
                paper.dragging = false;
                if (["mark", "under", "strike"].indexOf(t) >= 0) { if (paper.hasSel) paper.app.draw.mark(t); return; }
                if (moved || !s) return;
                if (t === "erase") { if (over && over.note) paper.doc.change([{ op: "delete", id: over.note.id }]); return; }
                if (t) return paper.app.draw.put(s, Qt.point(ev.x, ev.y));
                if (over && over.link) paper.app.follow(over.link);
                else if (over && over.note && over.note.type === "note") paper.app.draw.edit(over.note);
            }
            onDoubleClicked: if (!t && over && over.note) paper.app.draw.edit(over.note)
            onCanceled: { paper.from = null; paper.stroke = []; paper.dragging = paper.panning = false; paper.shift = null; }
        }

        readonly property int most: Math.min(paper.doc.pages, (Math.ceil(height / Math.max(20, paper.rows.length ? paper.tallestMin * paper.scale_ + paper.gap : 100)) + 3) * (paper.pairs ? 2 : 1))
        readonly property int first: { const n = paper.rows.length; if (!n) return 0; const r = paper.rows[Math.max(0, paper.rowAt(contentY) - 1)]; return Math.max(0, Math.min(r.a, paper.doc.pages - most)); }
        Repeater {
            model: flick.most
            Leaf {
                required property int index
                page: flick.first + ((index - flick.first) % flick.most + flick.most) % flick.most
                paper: flick.host
            }
        }

        // current drawing while dragging
        Shape {
            visible: paper.stroke.length > 1
            width: 1; height: 1
            preferredRendererType: Shape.CurveRenderer
            ShapePath {
                strokeColor: paper.tool.ink; strokeWidth: Math.max(1, paper.tool.width * paper.scale_)
                fillColor: "transparent"; capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin
                PathPolyline { path: paper.outline_ }
            }
        }
    }
    readonly property real tallestMin: rows.reduce((m, r) => Math.min(m, r.h), 1e6)
    readonly property var outline_: {
        const p = stroke, t = tool.name;
        if (p.length < 2 || t === "pen" || t === "brush") return p;
        const a = p[0], b = p[p.length - 1];
        if (t === "rect") return [a, Qt.point(b.x, a.y), b, Qt.point(a.x, b.y), a];
        if (t === "ellipse") { const o = [], cx = (a.x + b.x) / 2, cy = (a.y + b.y) / 2; for (let i = 0; i <= 48; i++) o.push(Qt.point(cx + Math.cos(i / 24 * Math.PI) * (b.x - a.x) / 2, cy + Math.sin(i / 24 * Math.PI) * (b.y - a.y) / 2)); return o; }
        if (t === "arrow") { const k = Math.atan2(b.y - a.y, b.x - a.x), l = Math.max(10, tool.width * scale_ * 4); return [a, b, Qt.point(b.x - l * Math.cos(k - 0.45), b.y - l * Math.sin(k - 0.45)), b, Qt.point(b.x - l * Math.cos(k + 0.45), b.y - l * Math.sin(k + 0.45))]; }
        return [a, b];
    }
    // with Shift: squares, circles, and straight lines
    function straight(a, q, t) {
        const dx = q.x - a.x, dy = q.y - a.y;
        if (t === "line" || t === "arrow") { const k = Math.round(Math.atan2(dy, dx) / (Math.PI / 12)) * (Math.PI / 12), l = Math.hypot(dx, dy); return Qt.point(a.x + l * Math.cos(k), a.y + l * Math.sin(k)); }
        const l = Math.max(Math.abs(dx), Math.abs(dy)); return Qt.point(a.x + l * Math.sign(dx || 1), a.y + l * Math.sign(dy || 1));
    }
    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: paper.rightRoom + 2; anchors.top: parent.top; anchors.topMargin: Math.max(2, paper.headroom - 8); anchors.bottom: parent.bottom; anchors.bottomMargin: 2 }
}
