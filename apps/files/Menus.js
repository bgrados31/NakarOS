.pragma library
.import Nakar.Parts as P

// Menus for Collection, for Menu.qml: { label, act, key, icon, danger, on } or { sep: true }. Action behavior lives
// in Actions.qml. `a` is the window.
const F = P.Format, sep = { sep: true };
const shrinkable = ["mp4", "mkv", "mov", "webm", "avi", "m4v", "jpg", "jpeg", "png", "webp", "bmp"];
const turnedOff = label => [{ label: label, act: "" }];

function trashItems(n) {
    return [{ label: qsTr("Restore"), act: "restore", icon: "restore" }, sep,
            { label: n > 1 ? qsTr("Delete all %1 permanently").arg(n) : qsTr("Delete permanently"), act: "deltrash", key: qsTr("Del"), icon: "close", danger: true },
            { label: qsTr("Empty Trash"), act: "empty", icon: "trash", danger: true }];
}
// for the selection
function items(a) {
    const sel = a.sel.entries, n = sel.length, one = n === 1 ? sel[0] : null, m = [];
    if (a.inTrash) return trashItems(n);
    if (one && one.broken) return [{ label: qsTr("Copy path"), act: "copyPath" }, { label: qsTr("Properties"), act: "props", key: qsTr("Alt+Enter") }, sep, { label: qsTr("Move to Trash"), act: "trash", key: qsTr("Del"), icon: "trash", danger: true }];
    m.push({ label: qsTr("Open"), act: "open", key: qsTr("Enter"), icon: one && one.isDir ? "folder" : "play" });
    if (sel.every(e => !e.isDir)) m.push({ label: qsTr("Open with…"), act: "openWith" });
    if (one && (a.inVirtual || F.parent(one.path) !== a.dir)) m.push({ label: qsTr("Show in folder"), act: "openParent" });
    if (one && one.isDir) m.push({ label: qsTr("Open in new tab"), act: "openTab", key: qsTr("Middle click") }, { label: qsTr("Open in new window"), act: "openWindow" },
                                 { label: qsTr("Terminal here"), act: "terminal:" + one.path, icon: "terminal" });
    if (one && one.cat === "archive") m.push(sep, { label: qsTr("Extract here"), act: "extract:here", icon: "archive" }, { label: qsTr("Extract to \"%1\"").arg(F.archiveStem(one.name)), act: "extract:folder" });
    if (one && one.cat === "image") m.push(sep, { label: qsTr("Set as wallpaper"), act: "wallpaper", icon: "image" }, { label: qsTr("Crop and draw"), act: "draw", icon: "pencil" });
    if (one && one.cat === "video") m.push(sep, { label: qsTr("Set as wallpaper"), act: "wallpaper", icon: "video" });
    // theme additions: "Use as player card"...
    if (one) (P.Theme.apps.fileActions || []).forEach((x, i) => { if (!x.kinds || x.kinds.indexOf(one.cat) >= 0) m.push({ label: x.label, act: "theme:" + i, icon: x.icon }); });
    const small = sel.filter(e => shrinkable.indexOf(e.suffix) >= 0).length;
    if (small && small === n) m.push({ label: n > 1 ? qsTr("Shrink %1 items").arg(n) : qsTr("Make a smaller copy"), act: "shrink" });
    m.push(sep, { label: qsTr("Copy"), act: "copy", key: "Ctrl+C", icon: "copy" }, { label: qsTr("Cut"), act: "cut", key: "Ctrl+X", icon: "cut" });
    if (one && one.isDir && a.clip.paths.length) m.push({ label: qsTr("Paste into folder"), act: "paste:" + one.path, icon: "paste" });
    m.push({ label: qsTr("Duplicate"), act: "duplicate", key: "Ctrl+D" },
           { label: one ? qsTr("Rename") : qsTr("Rename all %1…").arg(n), act: "rename", key: "F2", icon: "rename" },
           n > 1 && a.writable ? { label: qsTr("New folder with %1 items").arg(n), act: "gather", icon: "folderPlus" } : null,
           { label: n > 1 ? qsTr("Compress %1 items").arg(n) : qsTr("Compress"), act: "compress", icon: "archive" }, { label: qsTr("Compress with options…"), act: "pack" },
           sel.every(e => a.isStarred(e.path)) ? { label: qsTr("Unstar"), act: "star", icon: "star" } : { label: qsTr("Star"), act: "star", icon: "starLine" });
    m.push(sep, { label: n > 1 ? qsTr("Copy paths") : qsTr("Copy path"), act: "copyPath" });
    if (one) m.push({ label: qsTr("Properties"), act: "props", key: qsTr("Alt+Enter") });
    return m.filter(x => x).concat([sep, { label: qsTr("Move to Trash"), act: "trash", key: qsTr("Del"), icon: "trash", danger: true }]);
}
function steps(a) {
    const m = [];
    if (a.undo.verb) m.push({ label: qsTr("Undo %1").arg(a.undo.verb), act: "undo", key: "Ctrl+Z", icon: "undo" });
    if (a.undo.nextVerb) m.push({ label: qsTr("Redo %1").arg(a.undo.nextVerb), act: "redo", key: "Ctrl+Y" });
    return m.length ? m.concat([sep]) : m;
}
function view(a) {
    const ways = a.nacre ? viewItems(a) : [{ label: a.listView ? qsTr("View as cards") : qsTr("View as list"), act: "view", key: qsTr("Ctrl+Shift+L"), icon: a.listView ? "grid" : "list" }];
    return ways.concat([{ label: qsTr("Sort…"), act: "sortMenu", icon: "sort" }],
        a.inVirtual || a.inTrash ? [] : [{ label: a.showHidden ? qsTr("Hide hidden files") : qsTr("Show hidden files"), act: "hidden", key: "Ctrl+H", icon: "eye" }]);
}
function viewItems(a) {
    const way = (id, label, icon) => ({ label: label, act: "view:" + id, icon: icon, on: a.viewMode === id });
    return [way("cards", qsTr("Icons"), "grid"), way("list", qsTr("List"), "list")].concat(a.inVirtual || a.inTrash ? [] : [way("columns", qsTr("Columns"), "columns")]);
}
// view button: layout, sort, and options
function looks(a) {
    return viewItems(a).concat([sep], sort(a.sort).slice(0, -2), [sep, { label: qsTr("Group by type"), act: "grouped", on: a.grouped },
        a.inVirtual || a.inTrash ? null : { label: qsTr("Show hidden files"), act: "hidden", key: "Ctrl+H", on: a.showHidden },
        { label: qsTr("Use this view for all folders"), act: "everywhere" }].filter(x => x));
}
// blank area: the folder
function folder(a) {
    const m = steps(a);
    if (a.inTrash) return m.concat(a.listing.total ? [{ label: qsTr("Empty Trash"), act: "empty", icon: "trash", danger: true }, sep] : [], view(a));
    if (a.writable) m.push({ label: qsTr("New folder"), act: "mkdir", key: qsTr("Ctrl+Shift+N"), icon: "folder" }, { label: qsTr("New document…"), act: "newMenu", icon: "filePlus" }, { label: qsTr("Paste"), act: "paste", key: "Ctrl+V", icon: "paste" }, sep);
    return m.concat(view(a), [{ label: qsTr("Select all"), act: "all", key: "Ctrl+A" }, { label: qsTr("Refresh"), act: "refresh", key: "F5", icon: "refresh" }],
                    a.inVirtual ? [] : [sep, { label: qsTr("Terminal here"), act: "terminal", icon: "terminal" }, { label: qsTr("Folder usage"), act: "space" }, { label: qsTr("Properties"), act: "folderProps", key: qsTr("Alt+Enter") }]);
}
function more(a) {
    if (a.inTrash) return folder(a);
    return [{ label: qsTr("New tab"), act: "newTab", key: "Ctrl+T", icon: "plus" }, { label: qsTr("New window"), act: "newWindow", key: "Ctrl+N" }]
        .concat(a.closedTabs.length ? [{ label: qsTr("Reopen closed tab"), act: "reopen", key: qsTr("Ctrl+Shift+T") }] : [], [sep,
            { label: qsTr("Select all"), act: "all", key: "Ctrl+A" }, { label: qsTr("Invert selection"), act: "invert", key: "Ctrl+I" }, { label: qsTr("Refresh"), act: "refresh", key: "F5", icon: "refresh" }],
            a.inVirtual ? [] : [sep, a.places.isFav(a.dir) ? { label: qsTr("Remove from bookmarks"), act: "unfav:" + a.dir, key: "Ctrl+B", icon: "star" } : a.canFav ? { label: qsTr("Add to bookmarks"), act: "fav:" + a.dir, key: "Ctrl+B", icon: "star" } : null,
                { label: qsTr("Terminal here"), act: "terminal", icon: "terminal" }, { label: qsTr("Folder usage"), act: "space", icon: "drive" }, { label: qsTr("Copy folder path"), act: "copyDir" },
                { label: qsTr("Folder properties"), act: "folderProps", key: qsTr("Alt+Enter") }].filter(x => x));
}
// collapsed bar in a narrow window: everything
function all(a) {
    const m = a.sel.count ? items(a).concat([sep]) : folder(a).concat([sep]);
    return m.concat(more(a).filter(x => x.sep || !m.some(y => y.act === x.act))).filter((x, i, l) => !x.sep || (i && !l[i - 1].sep && i < l.length - 1));
}
// "New": folder, text file, or document from the system templates folder
function create(a) {
    if (!a.writable) return turnedOff(qsTr("Cannot create items here"));
    const t = a.actions.templates, at = a.actions.templatesDir;
    return [{ label: qsTr("Folder"), act: "mkdir", key: qsTr("Ctrl+Shift+N"), icon: "folder" }, { label: qsTr("Text file"), act: "touch", icon: "docs" }]
        .concat(t.length ? [sep] : [], t.map(x => ({ label: x.label, act: "template:" + x.path, icon: "file" })), at ? [sep, { label: t.length ? qsTr("Open templates folder") : qsTr("Add templates…"), act: "go:" + at }] : []);
}
// for a sidebar item
function place(a, path) {
    const m = [{ label: qsTr("Open"), act: "go:" + path }, { label: qsTr("Open in new tab"), act: "tab:" + path, key: qsTr("Middle click") }, { label: qsTr("Open in new window"), act: "window:" + path }];
    if (path === a.trashDir) m.push(sep, { label: qsTr("Empty Trash"), act: "empty", icon: "trash", danger: true });
    else if (a.places.isFav(path)) m.push(sep, { label: qsTr("Remove from bookmarks"), act: "unfav:" + path, icon: "star" });
    else if (!a.places.byPath[path]) m.push(sep, { label: qsTr("Add to bookmarks"), act: "fav:" + path, icon: "star" });
    return m;
}
function drive(d) {
    if (!d.mounted) return [{ label: qsTr("Open"), act: "mount:" + d.dev }, sep, { label: qsTr("Eject"), act: "eject:" + d.dev, icon: "eject" }];
    return [{ label: qsTr("Open"), act: "go:" + d.path }, { label: qsTr("Open in new window"), act: "window:" + d.path }, { label: qsTr("Folder usage"), act: "space:" + d.path }]
        .concat(d.eject ? [sep, { label: qsTr("Eject"), act: "eject:" + d.dev, icon: "eject" }] : []);
}

function sorts() {
    return [["name", qsTr("Name (A → Z)")], ["name-desc", qsTr("Name (Z → A)")], ["date-desc", qsTr("Newest first")], ["date", qsTr("Oldest first")],
            ["size-desc", qsTr("Largest first")], ["size", qsTr("Smallest first")], ["type", qsTr("By type")]];
}
function sortLabel(id) { const l = sorts(), s = l.find(x => x[0] === id); return s ? s[1] : id === "type-desc" ? qsTr("By type, reversed") : l[0][1]; }
function sort(cur) { return sorts().map(s => ({ label: s[1], act: "sort:" + s[0], on: s[0] === cur })).concat([sep, { label: qsTr("Use this view for all folders"), act: "everywhere" }]); }

function kinds() { return [["", qsTr("ALL")]].concat(P.Kinds.order.map(k => [k, P.Kinds.info[k].title])); }
function dates() { return [["", qsTr("ANY DATE")], ["today", qsTr("TODAY")], ["week", qsTr("Last 7 days")], ["month", qsTr("LAST 30 DAYS")], ["year", qsTr("THIS YEAR")]]; }
function choice(list, act, cur) { return list.map(x => ({ label: x[1], act: act + ":" + x[0], on: x[0] === cur })); }
function labelOf(list, id) { const f = list.find(x => x[0] === id); return f ? f[1] : list[0][1]; }
