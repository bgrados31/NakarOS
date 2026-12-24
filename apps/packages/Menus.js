.pragma library
.import Nakar.Parts as P

// Menus for Packages. Each entry specifies the action (`act`, from Actions) and its shortcut.
const sep = { sep: true };
function sorts() { return [["name", qsTr("Name")], ["date-desc", qsTr("Newest")], ["date", qsTr("Oldest")], ["size-desc", qsTr("Largest first")], ["size", qsTr("Smallest")], ["type", qsTr("Type")]]; }
function sortLabel(s) { const f = sorts().find(x => x[0] === s); return f ? f[1].toLowerCase() : s === "name-desc" ? qsTr("name, reversed") : qsTr("type, reversed"); }
// no dangling separators
function tidy(list) { const l = list.filter(x => x); return l.filter((e, i) => !e.sep || (i > 0 && i < l.length - 1 && !l[i - 1].sep)); }

function items(a) {
    const one = a.sel.one, edit = a.mode === "open" && a.pack.canEdit;
    if (a.mode === "home") return tidy([{ label: qsTr("Open"), act: "open", icon: "archive", key: qsTr("Enter") }, { label: qsTr("Show in folder"), act: "reveal:" + a.sel.paths[0], icon: "folder" }, sep, { label: qsTr("Copy"), act: "copy", icon: "copy", key: "Ctrl+C" }]);
    if (a.mode === "make") return tidy([one && !one.isDir ? { label: qsTr("Open"), act: "open", icon: "eye", key: qsTr("Enter") } : null, { label: qsTr("Quick look"), act: "look", icon: "eye", key: qsTr("Space") }, sep, { label: qsTr("Remove from playlist"), act: "remove", icon: "close", key: qsTr("Del") }]);
    return tidy([
        one ? { label: qsTr("Open"), act: "open", icon: one.isDir ? "folder" : "file", key: qsTr("Enter") } : null,
        one ? { label: qsTr("Quick look"), act: "look", icon: "eye", key: qsTr("Space") } : null,
        a.query && one ? { label: qsTr("Go to folder"), act: "parentOf", icon: "folder" } : null, sep,
        { label: one ? qsTr("Extract this") : qsTr("Extract selected"), act: "extract", icon: "download", key: "Ctrl+E" }, { label: qsTr("Extract to…"), act: "extractTo", icon: "folder", key: qsTr("Ctrl+Shift+E") },
        { label: qsTr("Copy"), act: "copy", icon: "copy", key: "Ctrl+C" }, sep,
        edit && one ? { label: qsTr("Rename"), act: "rename", icon: "rename", key: "F2" } : null,
        edit ? { label: qsTr("Remove from archive"), act: "remove", icon: "trash", key: qsTr("Del"), danger: true } : null
    ]);
}
function create(a) { return [{ label: qsTr("Files…"), act: "add", icon: "filePlus" }, { label: qsTr("A folder…"), act: "addFolder", icon: "folder" }, sep, { label: qsTr("New empty folder"), act: "mkdir", icon: "folderPlus", key: qsTr("Ctrl+Shift+N") }]; }
function source(a) { return [{ label: qsTr("Files…"), act: "newPack", icon: "filePlus" }, { label: qsTr("A folder…"), act: "newFolderPack", icon: "folder" }]; }
function folder(a) {
    if (a.mode === "home") return [{ label: qsTr("Open archive…"), act: "openPack", icon: "archive", key: "Ctrl+O" }, { label: qsTr("Compress files…"), act: "newPack", icon: "plus", key: "Ctrl+N" }, { label: qsTr("Compress a folder…"), act: "newFolderPack", icon: "folderPlus" }];
    if (a.mode === "make") return source(a).concat([{ label: qsTr("Paste"), act: "paste", icon: "paste", key: "Ctrl+V" }, sep]).concat(looks(a));
    return tidy((a.pack.canEdit ? [{ label: qsTr("Add files…"), act: "add", icon: "filePlus" }, { label: qsTr("Add a folder…"), act: "addFolder", icon: "folder" }, { label: qsTr("New folder"), act: "mkdir", icon: "folderPlus", key: qsTr("Ctrl+Shift+N") }, { label: qsTr("Paste"), act: "paste", icon: "paste", key: "Ctrl+V" }] : [])
        .concat([sep, { label: qsTr("Select all"), act: "all", icon: "check", key: "Ctrl+A" }, sep]).concat(more(a)));
}
// actions on the whole archive
function more(a) {
    const i = a.pack.info, w = a.work, pw = i && ["zip", "7z"].indexOf(i.format) >= 0 && a.pack.canEdit;
    return tidy([
        w.past.length ? { label: qsTr("Undo"), act: "undo", icon: "undo", key: "Ctrl+Z" } : null, w.future.length ? { label: qsTr("Redo"), act: "redo", icon: "redo", key: "Ctrl+Y" } : null, sep,
        i ? { label: qsTr("Test archive integrity"), act: "test", icon: "check" } : null,
        i ? { label: qsTr("Convert to another format…"), act: "convert", icon: "refresh" } : null,
        pw ? { label: i.encrypted ? qsTr("Change password…") : qsTr("Set password…"), act: "password", icon: "lock" } : null,
        pw && i.encrypted ? { label: qsTr("Remove password"), act: "unlock", icon: "lock" } : null, sep,
        { label: qsTr("Show in folder"), act: "showPack", icon: "folder" }, { label: qsTr("Open another archive…"), act: "openPack", icon: "archive", key: "Ctrl+O" }
    ]);
}
function looks(a) {
    return [{ label: qsTr("Icons"), act: "view:cards", on: a.viewMode !== "list" }, { label: qsTr("List"), act: "view:list", on: a.viewMode === "list", key: "Ctrl+L" }, sep]
        .concat(sorts().map(s => ({ label: s[1], act: "sort:" + s[0], on: a.sort === s[0] })));
}
function rules() { return [["ask", qsTr("If file exists: ask")], ["both", qsTr("If file exists: keep both")], ["replace", qsTr("If file exists: replace")], ["skip", qsTr("If file exists: skip")]]; }
function places(a, cur, near, act) {
    const seen = {}, x = a.places.xdg, out = [];
    const put = (label, p, icon) => { if (p && !seen[p]) { seen[p] = true; out.push({ label: label, act: act + ":" + p, on: p === cur }); } };
    put(near[0], near[1]); put(qsTr("Downloads"), x.DOWNLOAD); put(qsTr("Desktop"), x.DESKTOP); put(qsTr("Documents"), x.DOCUMENTS);
    a.prefs.get("dests").forEach(p => put(P.Format.pretty(p, a.homeDir), p));
    if (!seen[cur]) put(P.Format.pretty(cur, a.homeDir), cur);
    return out;
}
function dest(a) { return places(a, a.target, [qsTr("Next to archive"), a.pack.folder], "dest").concat([sep, { label: qsTr("Other folder…"), act: "destPick" }]); }
function makeIn(a) { return places(a, a.make.folder, a.make.items.length ? [qsTr("Next to originals"), P.Format.parent(a.make.items[0].path)] : ["", ""], "makeIn").concat([sep, { label: qsTr("Other folder…"), act: "makeFolder" }]); }
// what happens when extracting
function how(a) {
    const on = k => a.prefs.get(k);
    return [{ label: qsTr("In a new folder if multiple items"), act: "toggle:smart", on: on("smart") }, { label: qsTr("Open folder when done"), act: "toggle:openAfter", on: on("openAfter") },
            { label: qsTr("Move archive to Trash when done"), act: "toggle:trashAfter", on: on("trashAfter") }, sep]
        .concat(rules().map(r => ({ label: r[1], act: "rule:" + r[0], on: on("rule") === r[0] })));
}
function splits(a) { return a.make.splits.map(s => ({ label: s.label, act: "split:" + s.id, on: a.make.split === s.id })); }
function formats(a) { return a.make.formats.map(f => ({ label: f.label + "  ·  " + f.line, act: "format:" + f.id, on: a.make.format === f.id })); }
