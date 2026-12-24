.pragma library

// Menus for Documents. Each entry specifies the action (`act`, from Actions) and its shortcut.
const sep = { sep: true };
// no dangling separators
function tidy(list) { const l = list.filter(x => x), out = []; l.forEach(e => { if (!e.sep || (out.length && !out[out.length - 1].sep)) out.push(e); }); while (out.length && out[out.length - 1].sep) out.pop(); return out; }
function tabs() { return [{ id: "all", label: qsTr("Everything"), icon: "docs" }, { id: "pdf", label: "PDF", icon: "book" }, { id: "text", label: qsTr("Text files"), icon: "file" }, { id: "sheet", label: qsTr("Spreadsheets"), icon: "sheet" }, { id: "slides", label: qsTr("Presentations"), icon: "slides" }, { id: "star", label: qsTr("Favorites", "starred"), icon: "star" }]; }

function create(a) {
    return [{ label: qsTr("Open document…"), act: "pick", icon: "folder", key: "Ctrl+O" }, { label: qsTr("Write a text document"), act: "newText", icon: "rename", key: "Ctrl+N" }, { label: qsTr("Merge files into a PDF…"), act: "join", icon: "merge" }];
}
function home(a) { return create(a).concat([sep, { label: qsTr("Larger"), act: "zoomIn", icon: "plus", key: "Ctrl++" }, { label: qsTr("Smaller"), act: "zoomOut", icon: "minus", key: "Ctrl+−" }]); }
function items(a) {
    const one = a.sel.one, stars = a.sel.paths.every(p => a.isStarred(p)), pdf = a.sel.count > 1 && a.sel.paths.every(p => /\.pdf$/i.test(p));
    return tidy([one && { label: qsTr("Open"), act: "open", icon: "docs", key: qsTr("Enter") }, one && { label: qsTr("Quick look"), act: "look", icon: "eye", key: qsTr("Space") }, pdf && { label: qsTr("Merge into a PDF…"), act: "join", icon: "merge" }, sep,
        { label: stars ? qsTr("Remove from favorites", "star") : qsTr("Favorite", "document"), act: "star", icon: "star", key: "Ctrl+D" }, { label: qsTr("Copy"), act: "copyFile", icon: "copy", key: "Ctrl+C" }, one && { label: qsTr("Rename"), act: "rename", icon: "rename", key: "F2" },
        one && { label: qsTr("Show in folder"), act: "reveal", icon: "folder" }, sep, { label: qsTr("Move to Trash"), act: "trash", icon: "trash", key: qsTr("Del"), danger: true }]);
}
// right-click on a page: `spot` is where and `over` is what lies underneath
function page(a, spot, over) {
    const p = a.paper, n = over && over.note, can = a.doc.canEdit;
    if (n) return tidy([(n.type === "note" || n.type === "text" || n.text) && { label: can ? qsTr("Edit note") : qsTr("Read note"), act: "edit", icon: "rename", key: qsTr("Enter") }, n.text && { label: qsTr("Copy text"), act: "copy", icon: "copy" }, sep, can && { label: qsTr("Remove"), act: "remove", icon: "trash", key: qsTr("Del"), danger: true }]);
    if (over && over.link && over.link.url) return [{ label: qsTr("Copy link"), act: "link:" + JSON.stringify({ url: over.link.url }), icon: "copy" }];
    if (p.hasSel) return tidy([{ label: qsTr("Copy"), act: "copy", icon: "copy", key: "Ctrl+C" }, { label: qsTr("Search online"), act: "search", icon: "search" }, sep, can && { label: qsTr("Highlight"), act: "mark:mark", icon: "marker" }, can && { label: qsTr("Underline"), act: "mark:under", icon: "underline" }, can && { label: qsTr("Strikethrough"), act: "mark:strike", icon: "strike" }, can && { label: qsTr("Add a note"), act: "noteHere", icon: "note" }]);
    return tidy([can && spot && { label: qsTr("Add note here"), act: "noteAt:" + [spot.page, spot.x.toFixed(4), spot.y.toFixed(4)].join(","), icon: "note" }, { label: qsTr("Select page text"), act: "all", icon: "check", key: "Ctrl+A" }, sep].concat(looks(a)));
}
function pages(a) {
    return [{ label: qsTr("Rotate right"), act: "pTurn:90", icon: "rotate", key: "R" }, { label: qsTr("Rotate left"), act: "pTurn:-90", icon: "undo", key: qsTr("Shift+R") }, { label: qsTr("Duplicate"), act: "pDouble", icon: "copy", key: "D" }, sep,
        { label: qsTr("Insert pages after…"), act: "pInsert", icon: "filePlus", key: "U" }, { label: qsTr("Blank page after"), act: "pBlank", icon: "file" }, { label: qsTr("Extract to a new PDF…"), act: "pExtract", icon: "share", key: "E" }, sep, { label: qsTr("Remove"), act: "pDelete", icon: "trash", key: qsTr("Del"), danger: true }];
}
function text(a, e) {
    const some = e.selectedText !== "";
    return tidy([some && !e.readOnly && { label: qsTr("Cut"), act: "text:cut", icon: "cut", key: "Ctrl+X" }, some && { label: qsTr("Copy"), act: "text:copy", icon: "copy", key: "Ctrl+C" }, e.canPaste && !e.readOnly && { label: qsTr("Paste"), act: "text:paste", icon: "paste", key: "Ctrl+V" }, sep, { label: qsTr("Select all"), act: "text:selectAll", icon: "check", key: "Ctrl+A" }]);
}
function looks(a) {
    const p = a.paper;
    return [{ label: qsTr("Fit to width"), act: "fit:width", on: p.fit === "width", key: "W" }, { label: qsTr("Fit page"), act: "fit:page", on: p.fit === "page", key: "P" }, { label: qsTr("Actual size"), act: "zoom:100", on: p.fit === "free" && p.percent === 100, key: "Ctrl+0" }, sep,
        { label: qsTr("Two pages side by side"), act: "pairs", on: p.pairs, key: "D" }].concat(p.pairs ? [{ label: qsTr("Cover page alone"), act: "cover", on: p.cover }] : [], [{ label: qsTr("Dark paper"), act: "night", on: a.night, key: "N" }]);
}
// actions on the whole document
function more(a) {
    const d = a.doc, i = d.info || {}, pdf = a.paged && !i.office;
    return tidy([
        a.texted || pdf ? { label: qsTr("Save as…"), act: "saveAs", icon: "save", key: qsTr("Ctrl+Shift+S") } : a.paged ? { label: qsTr("Save as PDF…"), act: "saveCopy", icon: "save" } : null,
        !a.fresh && a.mode === "open" && { label: qsTr("Print…"), act: "print", icon: "print", key: "Ctrl+P" }, sep,
        a.paged && { label: qsTr("Slideshow"), act: "show", icon: "slides", key: "F5" }, { label: qsTr("Fullscreen"), act: "full", icon: "full", key: a.paged ? "F" : "F11" },
        a.texted && { label: qsTr("Wrap lines to window"), act: "wrap", on: a.prefs.get("wrap") }, a.texted && { label: qsTr("Find and replace…"), act: "replace", icon: "refresh", key: "Ctrl+H" }, a.sheeted && { label: qsTr("Show formulas"), act: "formulas", on: a.table.formulas }, sep,
        pdf && d.canEdit && { label: qsTr("Organize pages"), act: "arrange", icon: "grid", key: "O" }, pdf && (i.encrypted ? { label: qsTr("Save copy without password…"), act: "unprotect", icon: "lock" } : { label: qsTr("Save password-protected copy…"), act: "protect", icon: "lock" }), pdf && { label: qsTr("Save smaller copy…"), act: "light", icon: "archive" },
        a.paged && { label: qsTr("Export pages as images…"), act: "images", icon: "image" }, sep,
        !a.fresh && { label: a.isStarred(d.file) ? qsTr("Remove from favorites", "star") : qsTr("Favorite", "document"), act: "star", icon: "star", key: "Ctrl+D" }, !a.fresh && { label: qsTr("Copy file"), act: "copyFile", icon: "copy" }, !a.fresh && { label: qsTr("Show in folder"), act: "reveal", icon: "folder" },
        (i.office || a.sheeted) && { label: qsTr("Edit in LibreOffice"), act: "office", icon: "rename" }, !a.fresh && { label: qsTr("Document properties"), act: "info", icon: "info" }]);
}
const tools = [{ id: "mark", icon: "marker" }, { id: "under", icon: "underline" }, { id: "strike", icon: "strike" }, { id: "note", icon: "note" }, { id: "text", icon: "type" }, { id: "pen", icon: "pencil" }, { id: "brush", icon: "brush" }, { id: "sign", icon: "sign" }, { id: "erase", icon: "erase" }];
function shapes(a) { return [["rect", qsTr("Rectangle"), "rect"], ["ellipse", qsTr("Ellipse"), "ellipse"], ["line", qsTr("Line"), "line"], ["arrow", qsTr("Arrow"), "arrowLine"], ["image", qsTr("An image…"), "image"]].map(s => ({ label: s[1], act: "tool:" + s[0], icon: s[2] })); }
function widths(a) { return (a.tool.name === "brush" ? [6, 9, 12, 18, 26] : [1, 2, 3, 5, 8]).map((w, i) => ({ label: [qsTr("Very thin"), qsTr("Thin"), qsTr("Normal"), qsTr("Thick"), qsTr("Very thick")][i], act: "width:" + w, on: a.tool.width === w })); }
function letters(a) { return [9, 11, 12, 14, 18, 24, 36].map(s => ({ label: qsTr("Font size %1").arg(s), act: "letter:" + s, on: a.tool.size === s })); }
