import QtQuick
import Nakar.Parts
import Nakar.Files

// The open archive: info (`info`) and its contents as a tree. Inside, paths start with "/", representing the
// archive root, so file components browse it like any folder. Implicit parent directories are synthesized.
Item {
    id: pack
    required property var app
    property string file: ""
    property var info: null
    property bool loading: false
    property string error: ""
    property string errorCode: ""
    property string password: ""
    property var nodes: ({})                     // path → entry
    property var kids: ({})                      // folder -> its contents
    readonly property string name: info ? info.stem : Format.archiveStem(Format.baseName(file))
    readonly property string folder: Format.parent(file)
    readonly property bool canEdit: !!info && info.canEdit
    readonly property real ratio: info && info.size > 0 ? Math.min(1, info.packed / info.size) : 1       // compressed size relative to uncompressed contents
    signal loaded()

    function inner(p) { return p.replace(/^\/+/, ""); }          // as written in the archive
    function open(f) { close(); file = f; load(); }
    function close() { seq++; app.worker.stop(proc); proc = null; file = ""; info = null; error = errorCode = password = ""; nodes = {}; kids = {}; loading = false; }

    property var proc: null
    property int seq: 0
    function load(then) {
        const n = ++seq, rows = [];
        let head = null;
        app.worker.stop(proc);
        loading = true; error = errorCode = "";
        proc = app.worker.run(["open", file], password ? { password: password } : {}, r => {
            if (n !== seq) return;
            proc = null; loading = false;
            if (r.ok) { build(rows); info = head; loaded(); if (then) then(); return; }
            errorCode = r.code; error = r.error;
            loaded();
            if (r.code === "password") app.work.askPassword(password !== "", v => { password = v; load(then); });
        }, l => { if (l.items) l.items.forEach(i => rows.push(i)); else if (l.format) head = l; });
    }
    function build(rows) {
        const all = {}, inside = { "/": [] };
        const put = e => { all[e.path] = e; if (e.isDir) inside[e.path] = []; };
        const folder = p => {
            if (p === "/" || all[p]) return;
            put(Entry.make(Format.baseName(p), p, true, 0, 0));
            folder(Format.parent(p));
        };
        rows.forEach(r => {
            const e = Entry.make(r.name, "/" + r.path, r.dir, r.size, r.mtime);
            e.locked = r.encrypted; e.packed = r.packed; e.link = r.link;
            put(e);
            folder(Format.parent(e.path));
        });
        Object.keys(all).forEach(p => {
            const e = all[p], up = Format.parent(p);
            if (!inside[up]) inside[up] = [];                 // a file sharing a directory name: keep both
            inside[up].push(e);
        });
        // sum of folder contents
        Object.keys(all).forEach(p => {
            const e = all[p];
            if (e.isDir) return;
            for (let up = Format.parent(p); all[up] && up !== "/"; up = Format.parent(up)) { all[up].holds = (all[up].holds || 0) + 1; all[up].bytes = (all[up].bytes || 0) + e.size; }
        });
        Object.keys(all).forEach(p => { const e = all[p]; if (e.isDir) e.meta = [Format.plural(e.holds || 0, qsTr("file"), qsTr("files")), e.bytes ? Format.human(e.bytes) : ""].filter(x => x).join("  ·  "); });
        nodes = all; kids = inside;
    }
    // error in plain language
    readonly property var trouble: errorCode === "password" ? [qsTr("PASSWORD PROTECTED"), qsTr("Even file names are encrypted: password required to view contents")]
        : errorCode === "damaged" ? [qsTr("ARCHIVE IS DAMAGED"), qsTr("The download may have been interrupted. Try downloading it again")]
        : errorCode === "perm" ? [qsTr("NO PERMISSION"), qsTr("You don't have permission to read this file")]
        : errorCode ? [qsTr("CAN'T OPEN"), error] : null
}
