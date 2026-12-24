import QtQuick
import Nakar.Parts

// A document page. Rendered at its exact display size; at high zoom, only the visible tile.
Item {
    id: leaf
    required property Item paper
    property int page: 0
    readonly property var app: paper.app
    readonly property var doc: app.doc
    readonly property var size: doc.sizes[page] || null
    readonly property rect where: { paper.scale_; paper.rows; paper.contentW; paper.axis; return size ? paper.rectOf(page) : Qt.rect(0, 0, 0, 0); }
    readonly property string stamp: doc.stamp(page) + (app.night ? "n" : "")
    x: where.x; y: where.y; width: where.width; height: where.height
    visible: !!size

    // ── image ──
    readonly property int most: 2200
    readonly property int need: Math.ceil(width * paper.dpr)
    property int got: 0
    property int job: 0
    property string shown: ""                    // page and version currently shown
    onPageChanged: fresh()
    onStampChanged: { if (shown.split("|")[0] !== String(page)) fresh(); else want.restart(); }
    onNeedChanged: want.start()
    onSizeChanged: if (size && !shown) want.start()
    Component.onCompleted: fresh()
    Component.onDestruction: if (job) doc.drop(job)
    function fresh() { pic.source = ""; tile.clear(); shown = ""; got = 0; if (size) { paint(); doc.wantText(page); } }
    Timer { id: want; interval: leaf.shown ? 90 : 10; onTriggered: leaf.paint() }
    function paint() {
        if (!size || !visible) return;
        const w = Math.min(most, Math.max(40, need)), key = page + "|" + stamp;
        if (key === shown && Math.abs(w - got) < 2) return;
        if (job) doc.drop(job);
        const mine = job = doc.ask("paint", { page: page, w: w, night: app.night }, r => {
            if (mine !== leaf.job) return;
            leaf.job = 0;
            if (!r.ok) return;
            leaf.shown = key; leaf.got = w;
            pic.source = Format.url(r.file);
        });
    }
    Rectangle { anchors.fill: parent; anchors.margins: -1; color: "transparent"; border.width: 1; border.color: Theme.dark ? Theme.creamA(app.night ? 0.16 : 0) : Qt.rgba(0, 0.1, 0.12, 0.12) }
    Rectangle { anchors.fill: parent; color: leaf.app.night ? "#101012" : "#ffffff" }
    Image { id: pic; anchors.fill: parent; cache: false; asynchronous: true; retainWhileLoading: true; smooth: true; mipmap: false }
    // zoomed-in tile
    Image {
        id: tile
        property rect zone: Qt.rect(0, 0, 0, 0)
        property int job: 0
        function clear() { source = ""; zone = Qt.rect(0, 0, 0, 0); if (job) { leaf.doc.drop(job); job = 0; } }
        readonly property bool wanted: leaf.need > leaf.most
        visible: wanted && status === Image.Ready
        x: zone.x * leaf.width; y: zone.y * leaf.height; width: zone.width * leaf.width; height: zone.height * leaf.height
        cache: false; asynchronous: true; retainWhileLoading: true
        onWantedChanged: if (!wanted) clear()
        // visible region of this page, with a small margin
        readonly property string see: {
            if (!wanted) return "";
            const v = leaf.paper.view, m = 80;
            const a = Math.max(0, (v.contentX - leaf.x - m) / leaf.width), b = Math.max(0, (v.contentY - leaf.y - m) / leaf.height);
            const c = Math.min(1, (v.contentX + v.width - leaf.x + m) / leaf.width), d = Math.min(1, (v.contentY + v.height - leaf.y + m) / leaf.height);
            return c > a && d > b ? [a, b, c - a, d - b].join(" ") + " " + leaf.need + " " + leaf.stamp : "";
        }
        onSeeChanged: if (see) rest.restart()
        Timer {
            id: rest
            interval: 140
            onTriggered: {
                if (!tile.see) return;
                const c = tile.see.split(" ").slice(0, 4).map(Number), mine = leaf.doc.ask("paint", { page: leaf.page, w: leaf.need, clip: c, night: leaf.app.night }, r => {
                    if (mine !== tile.job) return;
                    tile.job = 0;
                    if (r.ok && tile.wanted) { tile.source = Format.url(r.file); tile.zone = Qt.rect(c[0], c[1], c[2], c[3]); }
                });
                if (tile.job) leaf.doc.drop(tile.job);
                tile.job = mine;
            }
        }
    }

    // ── overlays: search matches, selection ──
    Repeater {
        model: leaf.doc.hitsOf[leaf.page] || []
        Item {
            id: found
            required property int modelData
            readonly property bool on: modelData === leaf.doc.hit
            Repeater {
                model: leaf.doc.hits[found.modelData] ? leaf.doc.hits[found.modelData].boxes : []
                Rectangle {
                    required property var modelData
                    x: modelData[0] * leaf.width - 1; y: modelData[1] * leaf.height - 1; width: modelData[2] * leaf.width + 2; height: modelData[3] * leaf.height + 2
                    radius: Theme.angular ? 0 : 3; color: found.on ? "#80ff8a3d" : "#59ffd84a"; border.width: found.on ? 2 : 0; border.color: "#e8590c"
                }
            }
        }
    }
    Repeater {
        model: { leaf.paper.textRev; const r = leaf.paper.rangeOn(leaf.page); return r ? leaf.doc.boxesOf(leaf.page, r[0], r[1]) : []; }
        Rectangle {
            required property var modelData
            x: modelData[0] * leaf.width; y: modelData[1] * leaf.height; width: modelData[2] * leaf.width; height: modelData[3] * leaf.height
            color: Theme.fade(Theme.red, 0.32)
        }
    }
    Rectangle {
        readonly property var n: leaf.paper.heldNote
        readonly property var b: n && n.page === leaf.page ? leaf.paper.shift || n.box : null
        visible: !!b
        x: b ? b[0] * leaf.width - 3 : 0; y: b ? b[1] * leaf.height - 3 : 0; width: b ? b[2] * leaf.width + 6 : 0; height: b ? b[3] * leaf.height + 6 : 0
        color: leaf.paper.shift ? Theme.fade(Theme.red, 0.12) : "transparent"; border.width: 1.5; border.color: Theme.red; radius: Theme.angular ? 0 : 4
    }

    // ── form fields ──
    // keyed by name: saving a field reloads all of them, and the one being typed must stay mounted
    readonly property string holes: app.filling ? doc.fields.filter(f => f.page === page).map(f => f.id).join("\n") : ""
    Repeater {
        model: leaf.holes ? leaf.holes.split("\n") : []
        FormField { required property string modelData; id_: modelData; sheet: leaf }
    }
}
