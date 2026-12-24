import QtQuick
import Nakar.Parts

// Space usage: largest items inside a folder (can drill into each) and duplicate files. Items can be trashed from
// here; you can never select every copy in a duplicate group.
Dialog {
    id: box
    required property var app
    property string path: ""
    property string mode: "big"
    property var result: null                 // result, or null while scanning
    property var seen: ({ n: 0, t: 0 })
    property var marked: ({})
    property var worker: null
    readonly property var marks: Object.keys(marked)
    readonly property real most: result && result.items && result.items.length ? Math.max(1, result.items[0].size) : 1
    readonly property var rows: {
        if (!result || !result.ok) return [];
        if (mode === "big") return result.items || [];
        // each group: title and copies below
        return (result.groups || []).reduce((a, g, i) => a.concat([{ group: g }], g.paths.map(p => ({ path: p, size: g.size, of: i, dir: false }))), []);
    }
    readonly property real freed: marks.reduce((n, p) => n + marked[p], 0)

    function open(p, how) { path = p; if (how) mode = how; popup(); count(); }
    function count() {
        stop();
        result = null; marked = {}; seen = { n: 0, t: 0 };
        const p = path, m = mode;
        worker = app.engine.run([m, p], r => { if (p !== path || m !== mode) return; worker = null; result = r; }, g => { if (p === path && m === mode) seen = g; });
    }
    function stop() { if (worker) { const w = worker; worker = null; w.done = null; w.signal(15); } }
    onClosed: stop()
    function mark(r) {
        const m = Object.assign({}, marked);
        if (m[r.path] !== undefined) delete m[r.path];
        else {
            if (r.of !== undefined && result.groups[r.of].paths.every(p => p === r.path || m[p] !== undefined)) return app.say(qsTr("At least one copy must be kept"), true);
            m[r.path] = r.size;
        }
        marked = m;
    }
    // keep the first copy in each group
    function markSpare() { const m = {}; result.groups.forEach(g => g.paths.slice(1).forEach(p => m[p] = g.size)); marked = m; }

    boxWidth: 760
    title: qsTr("DISK USAGE")
    subtitle: {
        const where = Format.pretty(path, app.homeDir);
        if (!result || !result.ok) return where;
        if (mode === "big") return result.free !== undefined ? qsTr("%1  ·  %2  ·  %3 free").arg(where, Format.human(result.size), Format.human(result.free)) : qsTr("%1  ·  %2").arg(where, Format.human(result.size));
        return (result.groups || []).length ? qsTr("%1  ·  %2 can be freed").arg(where, Format.human(result.waste)) : qsTr("%1  ·  no duplicates").arg(where);
    }
    error: result && !result.ok ? result.msg : ""
    buttons: [{ text: qsTr("CLOSE"), act: "close" }].concat(marks.length ? [{ text: qsTr("MOVE TO TRASH  ·  %1").arg(Format.human(freed)), act: "trash", filled: true }] : [])
    enterAct: "close"
    onChosen: act => {
        if (act === "close") return close();
        app.actions.trash(marks, () => count());
        marked = {};
    }
    Column {
        width: parent.width; spacing: 12
        Row {
            spacing: 8
            Choice { options: [{ id: "big", label: qsTr("LARGEST ITEMS") }, { id: "same", label: qsTr("DUPLICATES") }]; current: box.mode; onPicked: id => { if (id !== box.mode) { box.mode = id; box.count(); } } }
            BarButton { visible: box.path !== "/" && box.mode === "big"; icon: "up"; tip: qsTr("Parent folder"); onActivated: { box.path = Format.parent(box.path); box.count(); } }
            BarButton { visible: box.mode === "same" && box.rows.length > 0; label: qsTr("SELECT EXTRAS"); tip: qsTr("One copy from each group will be kept"); onActivated: box.markSpare() }
        }
        Item {
            width: parent.width; height: Math.max(150, box.height - 330)
            Column {
                visible: !box.result
                anchors.centerIn: parent; spacing: 12
                PlayingBars { anchors.horizontalCenter: parent.horizontalCenter }
                Text { text: qsTr("Counting…  %1  ·  %2").arg(Format.plural(box.seen.n || 0, qsTr("file"), qsTr("files")), Format.human(box.seen.t || 0)); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
            }
            EmptyPage { visible: !!box.result && box.result.ok && !box.rows.length; anchors.centerIn: parent; width: parent.width - 40; title: box.mode === "big" ? qsTr("Empty folder") : qsTr("NO DUPLICATES"); line: box.mode === "big" ? "" : qsTr("No duplicate files found here") }
            ListView {
                id: view
                anchors.fill: parent; clip: true; boundsBehavior: Flickable.StopAtBounds
                model: box.rows
                delegate: Item {
                    id: row
                    required property var modelData
                    readonly property var g: modelData.group || null
                    readonly property string cat: modelData.dir ? "dir" : Kinds.of(Format.ext(modelData.path || ""))
                    width: view.width - 12; height: g ? 34 : 38
                    Text { visible: !!row.g; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: row.g ? qsTr("%1 identical  ·  %2 each").arg(row.g.paths.length).arg(Format.human(row.g.size)) : ""; color: Theme.gold; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 13 }
                    Rectangle { visible: !row.g && mouse.containsMouse; anchors.fill: parent; radius: Math.min(Theme.radius, 6); color: Theme.creamA(0.06) }
                    MouseArea {
                        id: mouse
                        visible: !row.g; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: { if (row.modelData.dir) { box.path = row.modelData.path; box.count(); } else { box.close(); box.app.openPath(row.modelData.path); } }
                    }
                    Check { visible: !row.g; x: 6; anchors.verticalCenter: parent.verticalCenter; checked: !row.g && box.marked[row.modelData.path] !== undefined; onToggled: box.mark(row.modelData) }
                    VIcon { visible: !row.g; x: 38; anchors.verticalCenter: parent.verticalCenter; name: Kinds.glyph(row.cat); size: 16; color: Kinds.tint(row.cat, "") }
                    Text {
                        visible: !row.g; x: 64; anchors.verticalCenter: parent.verticalCenter; width: size.x - x - 12 - (gauge.visible ? gauge.width + 12 : 0); elide: Text.ElideMiddle
                        text: row.g ? "" : box.mode === "big" ? Format.baseName(row.modelData.path) : Format.pretty(row.modelData.path, box.app.homeDir); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14
                    }
                    Bar { id: gauge; visible: box.mode === "big" && row.width >= 460; anchors.right: size.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; width: 150; value: row.g ? 0 : row.modelData.size / box.most }
                    Text { id: size; visible: !row.g; anchors.right: parent.right; width: 76; horizontalAlignment: Text.AlignRight; anchors.verticalCenter: parent.verticalCenter; text: row.g ? "" : Format.human(row.modelData.size); color: Theme.muted; font.family: Theme.cond; font.pixelSize: 14 }
                }
            }
            ScrollBar { target: view; anchors.right: parent.right; height: parent.height }
        }
    }
}
