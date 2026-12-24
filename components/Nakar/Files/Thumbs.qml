import QtQuick
import Nakar.Parts

// Thumbnails for visible files. `files`: path → its thumbnail, "" if none. Only visible ones are requested;
// an image that is not huge is shown as-is.
Item {
    id: mini
    required property var engine
    property var files: ({})
    property var asked: ({})
    readonly property int bigImage: 3 * 1024 * 1024
    readonly property var office: ["pdf", "doc", "docx", "odt", "ods", "odp", "xls", "xlsx", "ppt", "pptx", "rtf"]
    function wants(e) { return !e.isDir && !e.broken && e.size > 0 && (e.cat === "video" || (e.cat === "image" && e.size > bigImage) || (e.cat === "doc" && office.indexOf(e.suffix) >= 0)); }
    function picture(e) {
        if (!e || e.isDir || e.broken) return "";
        const t = files[e.path];
        if (t) return Format.url(t);
        return e.cat === "image" && (e.size <= bigImage || t === "") ? Format.url(e.path) : "";
    }
    function ask(entries) {
        const want = entries.filter(e => wants(e) && asked[e.path] !== e.mtime).map(e => { asked[e.path] = e.mtime; return e.path; });
        if (!want.length) return;
        const some = {};
        engine.run(["thumbs"].concat(want), r => {
            const m = {};
            want.forEach(p => m[p] = "");
            (r.files || []).forEach(f => m[f[0]] = f[1]);
            files = Object.assign({}, files, m);
        }, g => { if (g.thumb && g.file) { some[g.thumb] = g.file; burst.pending = some; if (!burst.running) burst.start(); } });
    }
    Timer { id: burst; property var pending: ({}); interval: 150; onTriggered: mini.files = Object.assign({}, mini.files, pending) }
}
