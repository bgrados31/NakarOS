.pragma library
.import Nakar.Parts as P

// Right-hand detail card: selection, multi-selection, or folder. `rows` are [name, value], and buttons are
// [text, action]. `pic` is the file whose preview image is shown.
const F = P.Format, K = P.Kinds;

function build(a) {
    const s = a.sel.entries;
    return s.length === 1 ? one(a, s[0]) : s.length ? several(a, s) : folder(a);
}
function sizeOf(a, e) {
    if (!e.isDir) return F.human(e.size);
    const i = a.infos[e.path];
    return i && i.ok ? F.human(i.size) + "  ·  " + F.plural(i.count, qsTr("item"), qsTr("items")) : qsTr("Calculating…");
}
function one(a, e) {
    const t = e.trash, i = a.infos[e.path];
    if (e.broken) return { heading: qsTr("Broken link"), title: e.name, sub: qsTr("The target no longer exists"), icon: "file", tint: P.Theme.danger, badge: "",
        rows: [[qsTr("POINTS TO"), e.target], [qsTr("MODIFIED"), F.date(e.mtime)]], first: [qsTr("MOVE TO TRASH"), "trash"] };
    return {
        heading: K.info[e.cat].one, title: e.name, icon: e.icon, pic: e, tint: K.tint(e.cat, e.suffix),
        sub: e.isDir ? qsTr("Folder") : [e.suffix.toUpperCase(), F.human(e.size)].filter(x => x).join(" · "),
        badge: e.isDir ? (i && i.ok ? String(i.count) : "") : e.suffix.toUpperCase(),
        rows: [[qsTr("SIZE"), sizeOf(a, e)]].concat(t ? [[qsTr("WAS IN"), F.pretty(F.parent(t.orig), a.homeDir)], [qsTr("DELETED"), F.date(t.when)]]
                                                   : [[qsTr("MODIFIED"), F.date(e.mtime)], [qsTr("LOCATION"), F.pretty(F.parent(e.path), a.homeDir)]]),
        first: a.inTrash ? [qsTr("RESTORE"), "restore"] : [qsTr("OPEN"), "open"],
        second: a.inTrash ? [qsTr("DELETE"), "deltrash"] : e.isDir ? [qsTr("TERMINAL"), "terminal:" + e.path] : [qsTr("OPEN WITH"), "openWith"]
    };
}
function several(a, s) {
    const dirs = s.filter(e => e.isDir).length, bytes = s.reduce((n, e) => n + e.size, 0);
    return {
        heading: qsTr("SELECTION"), title: F.plural(s.length, qsTr("item"), qsTr("items")), sub: "", icon: "copy", tint: P.Theme.cream, badge: String(s.length),
        rows: [[qsTr("FILES"), String(s.length - dirs)], [qsTr("FOLDERS"), String(dirs)], [qsTr("SIZE"), dirs ? qsTr("%1 + folders").arg(F.human(bytes)) : F.human(bytes)]],
        first: a.inTrash ? [qsTr("RESTORE"), "restore"] : [qsTr("COPY"), "copy"],
        second: a.inTrash ? [qsTr("DELETE"), "deltrash"] : [qsTr("MOVE TO TRASH"), "trash"]
    };
}
function folder(a) {
    const all = a.listing.counts, many = all.length > 5, rows = all.slice(0, many ? 4 : 5).map(c => [c.title, String(c.count)]), d = a.drives.current;
    if (many) rows.push([qsTr("EVERYTHING ELSE"), String(all.slice(4).reduce((n, c) => n + c.count, 0))]);
    const what = a.dir === a.places.recent ? qsTr("Files you opened recently") : a.dir === a.places.starred ? qsTr("Items you starred") : a.inTrash ? qsTr("Can be restored") : F.pretty(a.dir, a.homeDir);
    return {
        heading: a.inTrash ? qsTr("TRASH") : a.inVirtual ? qsTr("LIST") : qsTr("FOLDER"), title: a.places.label(a.dir), sub: what, icon: a.places.icon(a.dir), tint: P.Theme.cream,
        pic: a.sel.flat.find(e => e.cat === "image" && !e.broken) || null, badge: a.listing.readable ? String(a.listing.total) : "",
        rows: rows.length ? rows.concat(d && !a.inVirtual && !a.inTrash && rows.length < 5 ? [[qsTr("FREE SPACE"), F.human(d.free)]] : [])
                          : [[qsTr("EMPTY", "status"), !a.listing.readable ? qsTr("No permission") : a.listing.query ? qsTr("No results") : qsTr("No items")]],
        first: a.inTrash ? (a.listing.total ? [qsTr("EMPTY"), "empty"] : null) : a.writable ? [qsTr("NEW FOLDER"), "mkdir"] : null,
        second: a.inTrash || a.inVirtual ? null : [qsTr("TERMINAL"), "terminal"]
    };
}
