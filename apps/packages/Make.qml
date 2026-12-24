import QtQuick
import Nakar.Parts
import Nakar.Files

// What will be compressed and how. With an archive open (`app.converting`) these are the same options, to save in another format.
Item {
    id: make
    required property var app
    property var items: []
    property string name: ""
    property string folder: ""
    property string format: "zip"
    property int level: 3                        // 1 fast ... 5 smallest
    property string password: ""
    property bool encryptNames: true
    property int split: 0                        // MB per volume; 0 means single file
    property bool solid: false
    property bool verify: false
    property bool separate: false                // one archive per item
    property bool trashAfter: false
    property bool junk: true                     // exclude leftover files created by other OSes
    property var total: null                     // { size, files, folders, free }

    readonly property var formats: [{ id: "zip", label: "ZIP", line: qsTr("Opens on any computer") }, { id: "7z", label: "7Z", line: qsTr("Smaller size; other computers may need extra software") },
                                    { id: "tar.zst", label: "TAR.ZST", line: qsTr("Very fast, for Linux") }, { id: "tar.gz", label: "TAR.GZ", line: qsTr("Standard on Linux") },
                                    { id: "tar.xz", label: "TAR.XZ", line: qsTr("Smallest on Linux, and slowest") }, { id: "tar.bz2", label: "TAR.BZ2", line: qsTr("For older systems") },
                                    { id: "tar", label: "TAR", line: qsTr("Bundles files without compressing") }]
    readonly property var levels: [qsTr("Very fast"), qsTr("Fast"), qsTr("Normal"), qsTr("Small"), qsTr("Smallest")]
    readonly property var splits: [{ id: 0, label: qsTr("Single file") }, { id: 25, label: qsTr("25 MB, for email") }, { id: 100, label: "100 MB" }, { id: 700, label: qsTr("700 MB, a CD") }, { id: 4000, label: qsTr("4 GB, older USB drive") }]
    readonly property var info: formats.find(f => f.id === format) || formats[0]
    readonly property bool canPassword: format === "zip" || format === "7z"
    readonly property bool canSplit: canPassword
    readonly property bool canLevel: format !== "tar"
    readonly property bool converting: app.converting
    readonly property bool several: separate && items.length > 1 && !converting
    readonly property string file: folder + "/" + (clean(name) || qsTr("Archive")) + "." + format
    readonly property bool ready: converting ? !!app.pack.info : items.length > 0
    readonly property string summary: !items.length ? qsTr("Nothing yet") : total ? [Format.plural(total.files, qsTr("file"), qsTr("files")), Format.human(total.size)].join("  ·  ") : Format.plural(items.length, qsTr("item"), qsTr("items"))
    function clean(s) { return s.trim().replace(/[\/\0]/g, "-"); }
    function defaults() {
        const p = app.prefs;
        format = p.get("format"); level = p.get("level"); encryptNames = p.get("encryptNames"); junk = p.get("junk"); verify = p.get("verify");
        password = ""; split = 0; solid = false; separate = false; trashAfter = false;
    }
    function clear() { items = []; total = null; name = ""; folder = ""; defaults(); }

    function add(paths) {
        const have = items.map(e => e.path), fresh = paths.filter(p => have.indexOf(p) < 0);
        if (!fresh.length) return;
        app.engine.run(["stat"].concat(fresh), r => {
            const got = (r.items || []).map(i => { const e = Entry.make(i.name || Format.baseName(i.path), i.path, i.dir, i.size, i.mtime); if (i.dir) e.icon = app.places.icon(i.path); return e; });
            if (!got.length) return app.say(qsTr("Those files could not be found"), true);
            if (!items.length) begin(got);
            else app.say(Format.plural(got.length, qsTr("item added"), qsTr("items added")));
            items = items.concat(got);
            measure();
        });
    }
    // name and destination come from the first items added
    function begin(list) {
        const up = Format.parent(list[0].path), one = list.length === 1 ? list[0] : null;
        name = one ? one.isDir ? one.name : Format.archiveStem(one.name) : list.every(e => Format.parent(e.path) === up) && up !== app.homeDir ? app.places.label(up) : qsTr("Archive");
        folder = up;
        app.engine.run(["access", up], r => { if (r.ok && !r.writable) folder = app.places.xdg.DOWNLOAD; });
    }
    function drop(paths) { items = items.filter(e => paths.indexOf(e.path) < 0); measure(); if (!items.length) total = null; }
    property int seq: 0
    onJunkChanged: measure()
    function measure() {
        const n = ++seq;
        if (!items.length) return;
        app.worker.run(["estimate"], { paths: items.map(e => e.path), excludeJunk: junk }, r => { if (n === seq && r.ok) total = r; });
        items.filter(e => e.isDir && e.bytes === undefined).forEach(e => app.worker.run(["estimate"], { paths: [e.path], excludeJunk: junk }, r => {
            if (!r.ok) return;
            const known = Object.assign({}, e, { bytes: r.size, holds: r.files, meta: [Format.plural(r.files, qsTr("file"), qsTr("files")), Format.human(r.size)].join("  ·  ") });
            items = items.map(x => x.path === e.path ? known : x);
        }));
    }
    function setup() {                           // when converting: start from the current format
        defaults();
        name = app.pack.name; folder = app.pack.folder;
        const f = app.pack.info ? app.pack.info.format : "";
        format = formats.some(x => x.id === f) ? f : "zip";
        password = canPassword ? app.pack.password : "";
    }
    function remember() { const p = app.prefs; p.set("format", format); p.set("level", level); p.set("encryptNames", encryptNames); p.set("junk", junk); p.set("verify", verify); }
    function options() {
        return Object.assign({ format: format, level: level, excludeJunk: junk, verify: verify }, canSplit && split ? { volumeMB: split } : {}, format === "7z" ? { solid: solid } : {},
                             canPassword && password ? { encryptNames: encryptNames && format === "7z" } : {});
    }
}
