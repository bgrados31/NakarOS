import QtQuick
import Nakar.Parts

// Tool actions on the page, plus the two text editors: text over the page and a note's popup.
Item {
    id: draw
    required property var app
    property Item paper: null
    readonly property var doc: app.doc
    readonly property var tool: app.tool
    readonly property bool writing: put_.visible || bubble.visible
    anchors.fill: parent

    function hexed(boxes) { return boxes.map(b => b.map(v => Math.round(v * 1e5) / 1e5)); }
    // highlight, underline, or strike through the selection
    function mark(name, color) {
        const kinds = { mark: "highlight", under: "underline", strike: "strike" }, sel = paper.selBoxes();
        if (!sel.length) return;
        doc.change(sel.map(g => ({ op: "highlight", page: g.page, boxes: hexed(g.boxes), color: color || tool.colorOf(name), kind: kinds[name] })));
        paper.clearSel();
    }
    // a stroke or shape, from view coordinates to page coordinates
    function finish(page, pts, c) {
        const at = p => [(p.x - c.x) / c.width, (p.y - c.y) / c.height], n = tool.name;
        if (n === "pen" || n === "brush") {
            const list = [], min = 1.2;
            let last = null;
            pts.forEach((p, i) => { if (!last || i === pts.length - 1 || Math.hypot(p.x - last.x, p.y - last.y) >= min) { list.push(...at(p)); last = p; } });
            doc.change([{ op: "stroke", page: page, strokes: hexed([list]), width: tool.width, color: tool.color, opacity: n === "brush" ? 0.45 : 1 }]);
        } else {
            const a = at(pts[0]), b = at(pts[pts.length - 1]), flat = n === "line" || n === "arrow";
            doc.change([{ op: "shape", page: page, kind: n, box: hexed([flat ? [a[0], a[1], b[0] - a[0], b[1] - a[1]] : [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])]])[0], width: tool.width, color: tool.color }]);
        }
    }
    // click with a placement tool
    function put(s, at) {
        const n = tool.name;
        if (n === "note") bubble.start({ page: s.page, x: s.x, y: s.y });
        else if (n === "text") put_.start(s);
        else if (n === "sign") {
            const f = app.prefs.get("sign");
            if (!f) return app.sign();
            const z = doc.sizes[s.page], w = Math.min(0.32, 170 / z[0]), h = w * z[0] / f.aspect / z[1], x = Math.max(0, Math.min(1 - w, s.x - w / 2)), y = Math.max(0, Math.min(1 - h, s.y - h / 2));
            doc.change([{ op: "stroke", page: s.page, strokes: hexed(f.strokes.map(l => l.map((v, i) => i % 2 ? y + v * h : x + v * w))), width: f.width * w * z[0], color: tool.color, opacity: 1 }]);
            tool.name = "";
        } else if (n === "image") app.chooser.files(app.places.xdg.PICTURES || app.homeDir, p => {
            tool.name = "";
            const img = probe.createObject(draw, { source: Format.url(p[0]) });
            img.ready = (iw, ih) => {
                const z = doc.sizes[s.page], w = Math.min(0.4, iw * 0.75 / z[0]), h = Math.min(0.9, w * z[0] * ih / iw / z[1]);
                doc.change([{ op: "image", page: s.page, box: [Math.max(0, Math.min(1 - w, s.x - w / 2)), Math.max(0, Math.min(1 - h, s.y - h / 2)), w, h], path: p[0] }]);
                img.destroy();
            };
        }, { title: qsTr("Insert an image"), filters: [{ name: qsTr("Pictures"), globs: ["*.png", "*.jpg", "*.jpeg", "*.webp"] }] });
    }
    Component { id: probe; Image { property var ready: null; visible: false; asynchronous: true; onStatusChanged: if (status === Image.Ready && ready) ready(implicitWidth, implicitHeight); else if (status === Image.Error) { draw.app.say(qsTr("Could not read image"), true); destroy(); } } }
    function edit(n) {
        if (!n) return;
        paper.held = n.id;
        if (n.type === "text") put_.change(n); else bubble.show(n);
    }
    function close() { put_.done(); bubble.done(); }
    function closeIf(p) { if (bubble.visible && !bubble.contains(bubble.mapFromItem(null, p.x, p.y))) bubble.done(); }

    // ── text over the page ──
    Item {
        id: put_
        visible: false
        property var at: null                    // { page, x, y } or the note being edited
        property var old: null
        readonly property rect c: { if (!at || !draw.paper) return Qt.rect(0, 0, 0, 0); const v = draw.paper.view; v.contentX; v.contentY; draw.paper.scale_; const r = draw.paper.rectOf(at.page); return Qt.rect(r.x - v.contentX, r.y - v.contentY, r.width, r.height); }
        readonly property real pt: at && draw.doc.sizes[at.page] ? c.width / draw.doc.sizes[at.page][0] : 1
        x: at ? c.x + at.x * c.width : 0; y: at ? c.y + at.y * c.height : 0
        width: Math.max(60, Math.min(box.contentWidth + 14, (1 - (at ? at.x : 0)) * c.width)); height: box.contentHeight + 6
        function start(s) { old = null; at = { page: s.page, x: s.x, y: Math.max(0, s.y - 0.008) }; box.text = ""; visible = true; box.forceActiveFocus(); }
        function change(n) { old = n; at = { page: n.page, x: n.box[0], y: n.box[1] }; box.text = n.text || ""; visible = true; box.forceActiveFocus(); box.cursorPosition = box.length; }
        function done() {
            if (!visible) return;
            const t = box.text.trim(), a = at, o = old;
            visible = false; at = null; old = null;
            draw.app.refocus();
            if (o) { if (t !== (o.text || "")) draw.doc.change([t ? { op: "edit", id: o.id, text: t } : { op: "delete", id: o.id }]); return; }
            if (t) draw.doc.change([{ op: "text", page: a.page, x: a.x, y: a.y, w: Math.min(1 - a.x, (box.contentWidth + 14) / c.width || 0.4), text: t, size: draw.tool.size, color: draw.tool.colorOf("text") }]);
        }
        Rectangle { anchors.fill: parent; anchors.margins: -2; color: Qt.rgba(1, 1, 1, 0.92); border.width: 1.5; border.color: Theme.red; radius: Theme.angular ? 0 : 4 }
        TextEdit {
            id: box
            x: 3; y: 2; width: Math.max(50, (1 - (put_.at ? put_.at.x : 0)) * put_.c.width - 8)
            wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; color: draw.tool.colorOf("text"); selectByMouse: true
            font.family: "Noto Sans"; font.pixelSize: Math.max(5, draw.tool.size * put_.pt) // untranslated
            Keys.onEscapePressed: put_.done()
            Keys.onPressed: ev => { if ((ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter) && (ev.modifiers & Qt.ControlModifier)) { put_.done(); ev.accepted = true; } }
            onActiveFocusChanged: if (!activeFocus) Qt.callLater(put_.done)
        }
    }

    // ── note popup ──
    Item {
        id: bubble
        visible: false
        property var at: null
        property var old: null
        property bool can: true
        readonly property point p: {
            if (!at || !draw.paper) return Qt.point(0, 0);
            const v = draw.paper.view; v.contentX; v.contentY; draw.paper.scale_;
            const r = draw.paper.rectOf(at.page);
            return Qt.point(r.x - v.contentX + at.x * r.width, r.y - v.contentY + at.y * r.height);
        }
        width: 250; height: body.height + 20
        x: Math.max(8, Math.min(draw.width - width - 8, p.x + 20)); y: Math.max(8, Math.min(draw.height - height - 8, p.y + 12))
        function start(a) { old = null; at = a; can = true; words.text = ""; visible = true; words.forceActiveFocus(); }
        function show(n) { old = n; at = { page: n.page, x: n.box[0] + (n.type === "note" ? 0 : n.box[2] / 2), y: n.box[1] + n.box[3] / 2 }; can = draw.doc.canEdit; words.text = n.text || ""; visible = true; if (can) words.forceActiveFocus(); }
        function done() {
            if (!visible) return;
            const t = words.text.trim(), a = at, o = old;
            visible = false; at = null; old = null;
            draw.app.refocus();
            if (o) { if (can && t !== (o.text || "")) draw.doc.change([{ op: "edit", id: o.id, text: t }]); return; }
            if (t) draw.doc.change([{ op: "note", page: a.page, x: a.x, y: a.y, text: t, color: draw.tool.colorOf("note") }]);
            if (draw.tool.name === "note") draw.tool.name = "";
        }
        FloatShadow { anchors.fill: parent; visible: !Theme.plain }
        Rectangle { anchors.fill: parent; radius: Theme.angular ? 0 : 18; color: Theme.panel; border.width: 1; border.color: Theme.creamA(0.14) }
        Rectangle { x: 12; y: 12; width: 10; height: 10; radius: 5; color: bubble.old && bubble.old.color || draw.tool.colorOf("note") }
        Column {
            id: body
            x: 12; y: 10; width: parent.width - 24; spacing: 6
            Text { x: 18; width: parent.width - 48; elide: Text.ElideRight; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; text: bubble.old ? [bubble.old.author, bubble.old.date ? Theme.phrase(Format.when(bubble.old.date)) : ""].filter(s => s).join("  ·  ") || qsTr("Note") : qsTr("New note") }
            Flickable {
                width: parent.width; height: Math.max(54, Math.min(220, words.contentHeight + 6)); contentHeight: words.contentHeight + 6; clip: true; boundsBehavior: Flickable.StopAtBounds
                TextEdit {
                    id: words
                    width: parent.width; wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; readOnly: !bubble.can; selectByMouse: true
                    color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText; font.family: Theme.ui; font.pixelSize: 14
                    Keys.onEscapePressed: bubble.done()
                    Keys.onPressed: ev => { if ((ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter) && (ev.modifiers & Qt.ControlModifier)) { bubble.done(); ev.accepted = true; } }
                    onActiveFocusChanged: if (!activeFocus && bubble.can) Qt.callLater(bubble.done)
                    Text { visible: words.text === "" && !words.preeditText; text: qsTr("Write here"); color: Theme.muted; font: words.font }
                }
            }
        }
        VIcon {
            visible: !!bubble.old && bubble.can
            anchors.right: parent.right; anchors.rightMargin: 10; y: 8; name: "trash"; size: 17; color: rub.containsMouse ? Theme.danger : Theme.muted
            MouseArea { id: rub; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPressed: { const id = bubble.old.id; bubble.visible = false; bubble.old = null; draw.paper.held = null; draw.app.refocus(); draw.doc.change([{ op: "delete", id: id }]); } }
        }
    }
}
