import QtQuick
import Qt.labs.folderlistmodel
import Nakar.Parts
import Nakar.Files

// What is shown, grouped into `blocks`: contents of the archive folder or search matches, items to be
// compressed, and initially recently opened archives and those in Downloads. Also thumbnails.
Item {
    id: shelf
    required property var app
    property var blocks: []
    property int total: 0
    property bool ready: false
    property bool more: false                    // more results than shown
    property string query: ""
    readonly property int most: 2000
    signal changed()

    function order() {
        const by = app.sort.replace("-desc", ""), down = app.sort.endsWith("-desc");
        if (by !== "size") return Entry.order(by, down);
        const w = e => e.isDir ? e.bytes || 0 : e.size;
        return (a, b) => (down ? w(b) - w(a) : w(a) - w(b)) || Entry.byName(a, b);
    }
    function build() {
        const q = app.mode === "open" ? Format.fold(app.query.trim()) : "", sort = order();
        let out = [];
        more = false;
        if (app.mode === "home") out = [{ title: qsTr("Recently opened"), items: recents }, { title: qsTr("In Downloads"), items: downloads.filter(e => !recents.some(r => r.path === e.path)) }];
        else {
            let list = app.mode === "make" ? app.make.items.slice() : q ? [] : (app.pack.kids[app.dir] || []).slice();
            if (q) for (const p in app.pack.nodes) { if (Format.fold(app.pack.nodes[p].name).indexOf(q) >= 0) { if (list.length === most) { more = true; break; } list.push(app.pack.nodes[p]); } }
            out = [{ title: "", items: list.filter(e => e.isDir).sort(sort).concat(list.filter(e => !e.isDir).sort(sort)) }];
        }
        blocks = out.filter(b => b.items.length);
        total = blocks.reduce((n, b) => n + b.items.length, 0);
        query = q;
        ready = app.mode !== "open" || !app.pack.loading;
        changed();
    }

    // ── available archives ──────────────────────────────────────────────────
    property var recents: []
    property var downloads: []
    function reload() {
        app.engine.run(["recent", "200"], r => {
            recents = (r.items || []).filter(i => !i.dir && Kinds.of(Format.ext(i.path)) === "archive").slice(0, 12).map(i => named(i.path, i.size, i.mtime));
            build();
        });
    }
    function named(p, size, mtime) { const e = Entry.make(Format.baseName(p), p, false, size, mtime); e.cat = e.icon = "archive"; e.meta = Format.pretty(Format.parent(p), app.homeDir); return e; }
    Component.onCompleted: reload()
    FolderListModel {
        id: model
        folder: Format.url(shelf.app.places.xdg.DOWNLOAD)
        nameFilters: ["zip", "7z", "rar", "tar", "tar.*", "tgz", "txz", "tzst", "tbz2", "gz", "xz", "zst", "bz2", "iso", "cab", "zip.001", "7z.001"].map(x => "*." + x); caseSensitive: false
        showDirs: false; sortField: FolderListModel.Time
        onStatusChanged: soon.restart()
        onCountChanged: soon.restart()
    }
    Timer {
        id: soon
        interval: 60
        onTriggered: {
            const l = [];
            for (let i = 0; i < Math.min(60, model.count); i++) l.push(shelf.named(model.get(i, "filePath"), model.get(i, "fileSize"), model.get(i, "fileModified").getTime()));
            shelf.downloads = l;
            if (shelf.app.mode === "home") shelf.build();
        }
    }

    // ── thumbnails ──────────────────────────────────────────────────────────
    // Photos inside are extracted in small batches, only when it does not require reading an entire huge archive.
    Thumbs { id: mini; engine: shelf.app.engine }
    property var inside: ({})                    // internal path -> temp copy outside
    property var asked: ({})
    property int rounds: 0
    Connections { target: shelf.app.pack; function onLoadingChanged() { if (shelf.app.pack.loading) { shelf.inside = {}; shelf.asked = {}; } } }
    function picture(e) {
        if (!e) return "";
        if (app.mode !== "open") return mini.picture(e);
        return inside[e.path] ? Format.url(inside[e.path]) : "";
    }
    readonly property bool cheap: {
        const i = app.pack.info;
        if (!i || (i.encrypted && !app.pack.password)) return false;
        return i.size < 300 * 1024 * 1024 || !(i.solid || /^tar\.|^7z$|^rar$/.test(i.format));
    }
    function askThumbs(entries) {
        if (app.mode !== "open") return mini.ask(entries);
        if (!cheap) return;
        const want = entries.filter(e => e.cat === "image" && e.size > 0 && e.size < 6 * 1024 * 1024 && !/^(psd|xcf|kra|heic|heif|jxl|avif)$/.test(e.suffix) && !asked[e.path]).slice(0, 80);
        if (!want.length) return;
        want.forEach(e => asked[e.path] = true);
        const to = app.takenDir + "/v-" + app.stamp + "-m" + (++rounds), file = app.pack.file, marks = asked;
        app.worker.run(["extract", file, to], { password: app.pack.password, only: want.map(e => app.pack.inner(e.path)), smart: false, rule: "skip" }, r => {
            if (!r.ok || asked !== marks) return;
            const m = Object.assign({}, inside);
            want.forEach(e => m[e.path] = to + e.path);
            inside = m;
        }, (l, say) => { if (l.ask) say({ cancel: true }); });
    }
}
