.pragma library
.import Nakar.Parts as P

// Right-hand card: archive, selection, or multi-selection info. `rows` are [name, value], and buttons are [text, action].
const F = P.Format, K = P.Kinds;

function build(a) {
    const s = a.sel.entries;
    return s.length === 1 ? one(a, s[0]) : s.length ? several(a, s) : whole(a);
}
function saved(size, packed) { return size > 0 && packed < size ? qsTr("%1% smaller").arg(Math.round(100 * (1 - packed / size))) : qsTr("Same size"); }
function formatName(f) { return f.toUpperCase(); }
function facts(i) {
    return [[qsTr("FORMAT"), formatName(i.format)], [qsTr("INSIDE"), F.human(i.size)], [qsTr("COMPRESSED"), F.human(i.packed)], [qsTr("SAVES"), saved(i.size, i.packed)]]
        .concat(i.parts.length > 1 ? [[qsTr("PARTS"), String(i.parts.length)]] : [], i.encrypted ? [[qsTr("PASSWORD"), i.headersEncrypted ? qsTr("Yes, including names") : qsTr("Yes")]] : [], i.comment ? [[qsTr("COMMENT"), i.comment.trim()]] : []);
}
// contents by type: most common first
function kinds(a) {
    const n = {};
    for (const p in a.pack.nodes) { const e = a.pack.nodes[p]; if (!e.isDir) n[e.cat] = (n[e.cat] || 0) + 1; }
    return Object.keys(n).sort((x, y) => n[y] - n[x]).slice(0, 5).map(k => [K.info[k].title, String(n[k])]);
}
// size per category: top four, and the rest grouped together
function makeup(list) {
    const n = {};
    let all = 0;
    for (const e of list) { const b = (e.isDir ? e.bytes : e.size) || 0; if (b > 0) { n[e.cat] = (n[e.cat] || 0) + b; all += b; } }
    const l = Object.keys(n).sort((x, y) => n[y] - n[x]).map(k => ({ cat: k, bytes: n[k], part: n[k] / all })), rest = l.splice(l.length > 5 ? 4 : 5);
    if (rest.length) { const b = rest.reduce((t, e) => t + e.bytes, 0), o = l.find(e => e.cat === "other"); if (o) { o.bytes += b; o.part = o.bytes / all; } else l.push({ cat: "other", bytes: b, part: b / all }); }
    return l;
}
function whole(a) {
    const i = a.pack.info, f = a.pack.file, dir = a.dir !== "/" ? a.pack.nodes[a.dir] : null;
    if (dir) return { heading: qsTr("FOLDER"), title: dir.name, sub: qsTr("Inside \"%1\"").arg(F.baseName(f)), icon: "folder", entry: dir, rows: [[qsTr("CONTAINS"), F.plural(dir.holds || 0, qsTr("file"), qsTr("files"))], [qsTr("SIZE"), F.human(dir.bytes || 0)]] };
    return { heading: qsTr("ARCHIVE"), title: F.baseName(f), sub: i ? (i.folders ? qsTr("%1 in %2").arg(F.plural(i.files, qsTr("file"), qsTr("files")), F.plural(i.folders, qsTr("folder"), qsTr("folders"))) : F.plural(i.files, qsTr("file"), qsTr("files"))) : "", icon: "file",
             entry: { name: F.baseName(f), path: "", isDir: false, cat: "archive", suffix: i ? i.format.replace("tar.", "") : F.ext(f), icon: "archive", size: 0, mtime: 0, broken: false },
             rows: i ? facts(i).concat(kinds(a)) : [], calm: true, first: i ? [qsTr("TEST"), "test"] : null, second: i ? [qsTr("CONVERT"), "convert"] : null };
}
function one(a, e) {
    const files = e.isDir ? [[qsTr("CONTAINS"), F.plural(e.holds || 0, qsTr("file"), qsTr("files"))]] : [];
    return { heading: K.info[e.cat].one, title: e.name, icon: e.isDir ? "folder" : "file", entry: e,
             sub: e.isDir ? qsTr("Folder") : [P.Theme.phrase(K.info[e.cat].one), e.suffix.toUpperCase()].filter(x => x).join(" · "),
             rows: files.concat([[qsTr("SIZE"), F.human(e.isDir ? e.bytes || 0 : e.size)]], !e.isDir && e.packed > 0 ? [[qsTr("COMPRESSED"), F.human(e.packed)]] : [], e.mtime ? [[qsTr("MODIFIED"), F.date(e.mtime)]] : [],
                                a.query ? [[qsTr("LOCATION"), F.parent(e.path) === "/" ? qsTr("Archive root") : F.parent(e.path).slice(1)]] : [], e.link ? [[qsTr("LINK TO"), e.link]] : [], e.locked ? [[qsTr("PASSWORD"), qsTr("Yes")]] : []),
             first: [qsTr("EXTRACT"), "extract"], second: e.isDir ? [qsTr("ENTER"), "open"] : [qsTr("OPEN"), "open"] };
}
function several(a, s) {
    const dirs = s.filter(e => e.isDir).length;
    return { heading: qsTr("SELECTION"), title: F.plural(s.length, qsTr("item"), qsTr("items")), sub: "", icon: "copy",
             rows: [[qsTr("FILES"), String(s.length - dirs)], [qsTr("FOLDERS"), String(dirs)], [qsTr("SIZE"), F.human(a.chosenBytes)]], first: [qsTr("EXTRACT"), "extract"], second: [qsTr("COPY"), "copy"] };
}
