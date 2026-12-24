import QtQuick
import Nakar.Parts
import Nakar.Files
import Qt.labs.folderlistmodel
import Quickshell
import Quickshell.Io

// Folder contents, grouped and sorted: `blocks`. Also virtual lists (Recents, Starred, Trash),
// subfolder and file-content search results, and thumbnails.
Item {
    id: list
    required property var app
    required property var engine
    readonly property string dir: app.dir
    readonly property bool virtual: app.inVirtual || app.inTrash
    property bool showHidden: false
    property string sort: "name"             // name | date | size | type | used, with "-desc" reversed
    property bool rows: false                // list view: single group
    property bool flow: false                // no category grouping: folders then files, like list view
    onFlowChanged: soon()
    onSortChanged: soon()
    onRowsChanged: soon()

    property var blocks: []                  // [{ title, items, sub, more }]
    property var counts: []                  // [{ title, count }] per category
    property int total: 0
    property bool ready: false
    signal changed()
    // readable, and exists
    property bool readable: true
    property bool writable: true

    // ── source ──────────────────────────────────────────────────────────────
    property bool reloading: false
    function reload() { loadList(); reloading = true; Qt.callLater(() => reloading = false); }
    FolderListModel {
        id: model
        folder: list.dir && !list.reloading && !list.virtual ? Format.url(list.dir) : ""
        showDirsFirst: false; showDotAndDotDot: false; showHidden: list.showHidden; showOnlyReadable: false
        onStatusChanged: list.touched()
        onCountChanged: list.touched()
    }
    Connections {
        target: model
        function onDataChanged() { list.touched(); }
        function onRowsInserted() { list.touched(); }
        function onRowsRemoved() { list.touched(); }
        function onModelReset() { list.touched(); }
    }
    Timer { id: timer; interval: 40; onTriggered: list.build() }
    function soon() { timer.restart(); }
    function touched() { timer.restart(); if (!virtual) brokenTimer.restart(); }

    property var items: ({ dir: "", list: [] })      // items from a virtual list
    property int seq: 0
    function loadList() {
        if (!app.isVirtual(dir) && dir !== app.trashDir) return;     // without `virtual`: may not have noticed the change yet
        const d = dir, n = ++seq;
        const args = d === app.trashDir ? ["trashinfo"] : d === app.places.recent ? ["recent", "300"] : d === app.places.start ? ["recent", "24"] : ["stat"].concat(app.stars);
        engine.run(args, r => { if (n === seq && d === dir) { items = { dir: d, list: r.items || [] }; soon(); } });
    }
    onDirChanged: { ready = false; readable = writable = true; loadList(); stopSearch(); }
    Timer { id: listTimer; interval: 350; onTriggered: list.loadList() }
    function listSoon() { if (virtual) listTimer.restart(); }
    // trash can also change externally
    FolderListModel { folder: Format.url(list.app.trashDir); onCountChanged: if (list.app.inTrash) list.listSoon() }
    // and recents: any app can record there
    signal recentsTouched()
    FileView {
        id: used
        path: (Quickshell.env("XDG_DATA_HOME") || list.app.homeDir + "/.local/share") + "/recently-used.xbel"
        watchChanges: true; printErrors: false
        onFileChanged: { reload(); usedTimer.restart(); }
        // if it does not exist yet, poll occasionally until it appears
        property bool missing: false
        onLoadFailed: missing = true
        onLoaded: if (missing) { missing = false; usedTimer.restart(); }
    }
    Timer { interval: 3000; repeat: true; running: used.missing; onTriggered: used.reload() }
    Timer { id: usedTimer; interval: 250; onTriggered: { list.recentsTouched(); if (list.dir === list.app.places.recent || list.dir === list.app.places.start) list.listSoon(); } }

    // broken symlinks: Qt does not list them
    property var broken: ({ dir: "", list: [] })
    Timer {
        id: brokenTimer
        interval: 300
        onTriggered: {
            const d = list.dir;
            list.engine.run(["broken", d], r => {
                if (d !== list.dir || (list.broken.dir === d && JSON.stringify(r.items) === JSON.stringify(list.broken.list))) return;
                list.broken = { dir: d, list: r.items || [] };
                list.soon();
            });
        }
    }

    // ── buscar ──────────────────────────────────────────────────────────────
    property string query: ""
    property string findKind: ""             // a Kinds category; "" for all
    property string findDate: ""             // today | week | month | year
    onQueryChanged: { if (!query) { findKind = ""; findDate = ""; } soon(); searchDeep(); }
    onFindKindChanged: soon()
    onFindDateChanged: soon()
    onShowHiddenChanged: if (query) searchDeep()
    property var deep: ({ q: "", items: [], more: false })           // inside subfolders
    property var inside: ({ q: "", items: [] })                      // inside file contents
    property int searching: 0
    property int findSeq: 0
    property var running: []
    function stopSearch() {
        findSeq++;
        running.forEach(p => { try { p.running = false; } catch (e) {} });
        running = []; searching = 0; deepTimer.stop();
        deep = { q: "", items: [], more: false };
        inside = { q: "", items: [] };
    }
    function searchDeep() {
        stopSearch();
        if (query.trim().length >= 2 && !virtual) { searching = 1; deepTimer.restart(); }
    }
    Timer {
        id: deepTimer
        interval: 350
        onTriggered: {
            const n = list.findSeq, q = list.query.trim(), d = list.dir;
            list.searching = 2;
            const got = (key, r) => {
                if (n !== list.findSeq) return;
                list[key] = { q: q, items: r.items || [], more: !!r.more };
                list.searching--;
                list.soon();
            };
            list.running = [list.engine.run(["find", d, q, list.showHidden ? "1" : "0"], r => got("deep", r)),
                            list.engine.run(["content", d, q], r => got("inside", r))];
        }
    }
    function keeps(e) {
        if (findKind && e.cat !== findKind) return false;
        if (!findDate || !e.mtime) return true;
        const now = new Date(), day = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
        return e.mtime >= (findDate === "today" ? day : findDate === "week" ? day - 6 * 86400000 : findDate === "month" ? day - 29 * 86400000 : new Date(now.getFullYear(), 0, 1).getTime());
    }

    // ── group and sort ──────────────────────────────────────────────────────
    function entry(name, path, isDir, size, mtime) {
        const e = Entry.make(name, path, isDir, size, mtime);
        if (isDir) e.icon = app.places.icon(path);
        return e;
    }
    function build() {
        if (!dir || (virtual ? items.dir !== dir : model.status !== FolderListModel.Ready)) return;
        const q = Format.fold(query.trim()), all = [];
        const add = e => { if ((!q || (Format.fold(e.name).indexOf(q) >= 0 && keeps(e))) && app.picker.shows(e)) all.push(e); };
        if (virtual) items.list.forEach(it => {
            const e = entry(it.name || Format.baseName(it.path), it.path, it.dir, it.size, it.when || it.mtime);
            e.used = it.used || it.when || 0;
            e.meta = Format.pretty(Format.parent(it.orig || it.path), app.homeDir);
            if (it.orig) e.trash = { orig: it.orig, when: it.when };
            add(e);
        });
        else for (let i = 0; i < model.count; i++)
            add(entry(model.get(i, "fileName"), model.get(i, "filePath"), model.get(i, "fileIsDir"), model.get(i, "fileSize"), model.get(i, "fileModified").getTime()));
        if (!virtual && broken.dir === dir) broken.list.forEach(b => {
            if (!showHidden && b.name.startsWith(".")) return;
            const e = entry(b.name, b.path, false, 0, b.mtime);
            e.cat = "other"; e.icon = "file"; e.meta = qsTr("Broken link"); e.broken = true; e.target = b.target;
            add(e);
        });

        // Recents always sorts by open time, and Trash by deletion time: newest first
        const by = virtual && dir !== app.places.starred ? "used" : sort.replace("-desc", ""), down = by === "used" || sort.endsWith("-desc");
        const order = Entry.order(by, down);
        const dirs = all.filter(e => e.isDir).sort(order), files = all.filter(e => !e.isDir).sort(order);
        let out = [];
        if (by === "date" || by === "used") {
            const mixed = all.sort(order), now = new Date();
            if (rows || dir === app.places.start) out = [{ title: dir === app.places.start ? qsTr("RECENTLY OPENED") : "", items: mixed }];
            else mixed.forEach(e => {
                const t = Format.dateBand(by === "used" ? e.used : e.mtime, now);
                if (!out.length || out[out.length - 1].title !== t) out.push({ title: t, items: [] });
                out[out.length - 1].items.push(e);
            });
        } else if (rows || flow) out = [{ title: "", items: dirs.concat(files) }];
        else out = Kinds.order.map(k => ({ title: Kinds.info[k].title, items: k === "dir" ? dirs : files.filter(e => e.cat === k) }));
        out = out.filter(b => b.items.length);

        let n = all.length;
        const counted = q ? all.slice() : all;
        if (q) {
            const shown = {};
            all.forEach(e => shown[e.path] = true);
            const more = (src, title, meta) => {
                if (Format.fold(src.q) !== q) return;
                const found = src.items.filter(it => !shown[it.path]).map(it => {
                    const e = entry(Format.baseName(it.path), it.path, it.dir, it.size, it.mtime);
                    e.meta = meta(it);
                    return e;
                }).filter(e => keeps(e) && app.picker.shows(e));
                found.forEach(e => { shown[e.path] = true; counted.push(e); });
                if (found.length) out.push({ title: title, sub: true, more: !!src.more, items: found });
                n += found.length;
            };
            more(deep, qsTr("IN SUBFOLDERS"), it => Format.parent(it.path).slice(dir === "/" ? 1 : dir.length + 1));
            more(inside, qsTr("IN CONTENTS"), it => it.snip || Format.pretty(Format.parent(it.path), app.homeDir));
        }
        const per = {};
        counted.forEach(e => per[e.cat] = (per[e.cat] || 0) + 1);
        counts = Kinds.order.filter(k => per[k]).map(k => ({ title: Kinds.info[k].title, count: per[k] }));
        total = n;
        blocks = out;
        ready = true;
        changed();
        if (!virtual && (model.count === 0 || looked !== dir)) look();
    }
    property string looked: ""
    // writable? And if empty: really empty, no permission, or missing?
    signal gone(string path, string parent)
    function look() {
        const d = looked = dir;
        engine.run(["access", d], r => {
            if (d !== dir || !r.ok) return;
            if (!r.exists) return gone(d, r.parent || app.homeDir);
            readable = r.readable; writable = r.writable;
        });
    }

    // ── miniaturas ──────────────────────────────────────────────────────────
    Thumbs { id: mini; engine: list.engine }
    readonly property alias thumbs: mini.files
    function picture(e) { return mini.picture(e); }
    function askThumbs(entries) { mini.ask(entries); }
}
