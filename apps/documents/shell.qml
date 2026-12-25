//@ pragma AppId org.nakar.documents
import QtQuick
import Nakar.Parts
import Nakar.Files
import Quickshell
import Quickshell.Io
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "tactical" as Tactical     // Quickshell only knows folders imported here; the face is loaded on demand
import "nacre" as Nacre

// Documents: read, annotate, and organize PDFs; view Word, presentations, and spreadsheets; and write text. This file holds
// state and is shared across all themes; the UI lives in the face (`look`, nacre/ or tactical/). Pieces:
//   Doc open document and edits · Paper and Leaf pages · Tool and Draw tools · Table spreadsheets · Writer text
//   PageList thumbnails and reordering · Shelf available documents · Actions commands · KeyMap.js keys · Menus.js menus
AppWindow {
    id: win
    title: doc.file ? qsTr("%1 · Documents").arg(doc.name) : fresh ? qsTr("New text · Documents") : qsTr("Documents")
    implicitWidth: 1320; implicitHeight: 860

    // ── face: provided by the theme ───────────────────────────────────────
    // Provides: page (start-page Field), paper, table, writer, pageList, quick, behind, focusSearch(t), middleX, and toastY
    readonly property var look: face.item
    readonly property var page: look ? look.page : null
    readonly property var paper: look ? look.paper : null
    readonly property var table: look ? look.table : null
    readonly property var writer: look ? look.writer : null
    readonly property var pageList: look ? look.pageList : null
    readonly property var draw: look ? look.draw : null
    readonly property var quick: look ? look.quick : null
    readonly property Item behind: look ? look.behind : null

    // ── state ───────────────────────────────────────────────────────────────
    property string mode: "home"                 // home: start page · open: a document
    property bool fresh: false                   // a new text document with no file yet
    readonly property bool paged: mode === "open" && doc.kind === "pdf"
    readonly property bool sheeted: mode === "open" && doc.kind === "sheet"
    readonly property bool texted: mode === "open" && (doc.kind === "text" || fresh)
    property bool marking: false                 // annotation tools visible
    property bool arranging: false               // reorder pages
    property bool full: false
    property bool showing: false                 // presentation: one page at a time, fullscreen
    readonly property bool filling: paged && doc.fields.length > 0 && tool.name === "" && !arranging
    readonly property bool dirty: texted ? !!writer && writer.dirty : doc.dirty
    readonly property bool night: prefs.get("night")
    readonly property string side: prefs.get("side")            // left column: "" | pages | index | notes
    property string tab: "all"                   // portada: all | pdf | text | sheet | slides | star
    property string query: ""

    function openFile(p, pass) {
        if (!p) return;
        guard(() => {
            place.keep();
            reset();
            mode = "open";
            if (quick) quick.close();
            Quickshell.execDetached(nakar("recent", "add", p, "documents"));
            doc.open(p, pass);
        });
    }
    function newText() { guard(() => { place.keep(); reset(); doc.close(); fresh = true; mode = "open"; writer.start("", false); refocus(); }); }
    function goHome() { guard(() => { place.keep(); reset(); doc.close(); mode = "home"; listing.build(); refocus(); }); }
    function reset() { toast.text = ""; marking = arranging = fresh = false; stopShow(); tool.name = ""; doc.query = ""; doc.hits = []; doc.hit = -1; if (paper) { paper.clearSel(); paper.held = null; } }
    Connections {
        target: doc
        function onOpened() {
            if (doc.kind === "text") win.writer.start(doc.info.text || "", !!doc.info.readOnly, place.of(doc.file).at || 0);
            else if (doc.kind === "sheet") win.table.start(place.of(doc.file).sheet || 0);
            else place.back();
            if (doc.info.recovered) win.say(qsTr("Recovered unsaved changes  ·  Ctrl+S to save"));
            else if (doc.info.signed) win.say(qsTr("Digitally signed: editing it will invalidate the signature"));
            else if (doc.info.hasForm && doc.canEdit && !doc.dirty) win.say(qsTr("This document is fillable: click the fields to type"));
            win.refocus();
        }
        function onRewritten() {
            if (win.dirty) return change.popup();
            place.keep(); doc.load(() => win.say(qsTr("Reloaded: file changed on disk")));
        }
        function onTroubleChanged() { if (doc.trouble && doc.trouble.code === "password" && !doc.loading) win.askPassword(); }
    }
    function askPassword() { ask.ask(qsTr("PASSWORD"), "", v => openFile(doc.file, v), qsTr("OPEN"), true); }

    // ── unsaved changes ─────────────────────────────────────────────────────
    // guard(cb): continues with cb when nothing is pending or after the user chooses what to do
    property var after: null
    function guard(cb) {
        if (draw) draw.close();
        if (!dirty) return cb();
        after = cb;
        unsaved.popup();
    }
    mayClose: () => { if (draw) draw.close(); if (!dirty) { place.keep(); return true; } guard(() => { place.keep(); Qt.quit(); }); return false; }
    Dialog {
        id: unsaved
        title: qsTr("SAVE CHANGES?")
        subtitle: win.fresh ? qsTr("This text has not been saved to a file yet.") : qsTr("\"%1\" has unsaved changes.").arg(doc.name)
        buttons: [{ text: qsTr("CANCEL"), act: "no" }, { text: qsTr("DON'T SAVE"), act: "drop" }, { text: qsTr("SAVE"), act: "save", filled: true }]
        enterAct: "save"
        onChosen: act => {
            shown = false;
            const go = win.after; win.after = null;
            if (act === "drop") { if (win.writer) win.writer.dirty = false; doc.forget(go); }
            else if (act === "save") win.actions.save(ok => { if (ok) go(); });
        }
        onClosed: win.refocus()
    }
    Dialog {
        id: change
        title: qsTr("CHANGED ON DISK"); subtitle: qsTr("Another app saved \"%1\" while you had unsaved changes.").arg(doc.name)
        buttons: [{ text: qsTr("RELOAD"), act: "load" }, { text: qsTr("KEEP MINE"), act: "keep", filled: true }]
        enterAct: "keep"
        onChosen: act => { shown = false; if (act === "load") { if (win.writer) win.writer.dirty = false; doc.load(); } else win.mine = true; }
        onClosed: win.refocus()
    }
    property bool mine: false                    // when saving, overwrite changes made by another program
    property string unsign: ""                   // signed file accepted to be saved even though its signature becomes invalid

    // ── reading progress per document ───────────────────────────────────────
    QtObject {
        id: place
        function of(p) { return (win.prefs.get("places") || {})[p] || {}; }
        function keep() {
            if (win.mode !== "open" || !doc.file || !doc.info) return;
            const all = Object.assign({}, win.prefs.get("places")), was = Object.assign({}, all[doc.file]);
            delete all[doc.file];
            was.t = Date.now();
            if (doc.kind === "pdf" && win.paper) {
                const p = win.paper;
                p.note(p.headroom);
                Object.assign(was, { page: p.page, of: doc.pages, end: p.atEnd || p.page + (p.rows[p.row] && p.rows[p.row].b >= 0 ? 1 : 0) >= doc.pages - 1, f: +(p.place.f || 0).toFixed(4), fit: p.fit, free: +p.free.toFixed(3), pairs: p.pairs, cover: p.cover });
            } else if (doc.kind === "sheet") was.sheet = win.table.sheet;
            else if (doc.kind === "text") was.at = win.writer.cursor;
            all[doc.file] = was;
            const keys = Object.keys(all);
            keys.slice(0, Math.max(0, keys.length - 300)).forEach(k => delete all[k]);
            win.prefs.set("places", all);
        }
        function back() {
            const p = win.paper, w = of(doc.file);
            p.pairs = !!w.pairs; p.cover = !!w.cover;
            p.fit = w.fit || (doc.sort === "slides" ? "page" : "auto"); if (w.free) p.free = w.free;
            p.place = { row: Math.min(p.rowOf(w.page || 0), Math.max(0, p.rows.length - 1)), f: w.f || 0, vy: p.headroom };
            p.settle();
            if (!w.page && !w.f) p.jump(0);
        }
    }
    Timer { interval: 20000; repeat: true; running: win.mode === "open" && win.visible; onTriggered: place.keep() }
    function place_done() { place.keep(); listing.build(); }
    // newly created file: can be opened from the notification
    function quickDone(path) { made = path; madeRest.restart(); }
    function openFolder(p) { Quickshell.execDetached(nakar("app", "files", p)); }
    function revealPath(p) { Quickshell.execDetached(nakar("show", p)); }
    property string made: ""
    Timer { id: madeRest; interval: 9000; onTriggered: win.made = "" }

    // ── navigation ──────────────────────────────────────────────────────────
    function follow(l) {
        if (l.page !== undefined) return paper.goTo(l.page, l.y || 0, true);
        if (!l.url) return;
        ask.confirm(qsTr("OPEN LINK"), qsTr("This document wants to open:\n%1").arg(l.url), () => Quickshell.execDetached(["xdg-open", l.url]), qsTr("OPEN"));
    }
    Connections {
        target: doc
        function onShown(h) {
            if (win.paged) win.paper.reveal(h.page, h.boxes[0]);
            else if (win.sheeted) win.table.go(h.sheet, h.row, h.col);
        }
    }
    function find(q) { if (mode === "home") query = q; else if (texted) writer.find(q); else if (q !== doc.query) doc.find(q, paged ? paper.page : table.sheet); }
    function nextHit(d) { if (texted) writer.nextHit(d); else doc.nextHit(d); }
    signal fieldAsked(string id)
    function nextField(f, d) {
        const l = doc.fields.filter(x => x.type === "text" && !x.readOnly), i = l.findIndex(x => x.id === f.id), n = l[(i + d + l.length) % l.length];
        refocus();
        if (n) { paper.reveal(n.page, n.box); Qt.callLater(() => fieldAsked(n.id)); }
    }
    property var optionCb: null
    function pickOption(at, list, now, cb) { optionCb = cb; menu.openAt(at.x, at.y, list.map((t, i) => ({ label: t, act: "option:" + i, on: t === now }))); options = list; }
    property var options: []

    function toggleMarking() {
        if (!paged) return;
        if (!doc.canEdit && !marking) return doc.change([]);
        marking = !marking; arranging = false;
        if (!marking) { draw.close(); tool.name = ""; paper.held = null; }
    }
    function toggleArranging() { if (!paged) return; draw.close(); marking = false; tool.name = ""; arranging = !arranging; }
    function sign() { pad.start(); }
    function toggleFull() { full = !full; win.fullscreen = full; }
    function startShow() { if (!paged) return; marking = arranging = false; tool.name = ""; paper.held = null; showBlack = false; showPage = paper.page; showing = true; win.fullscreen = true; }
    property bool showBlack: false               // black screen so the audience looks at the speaker
    property int showPage: 0
    function showStep(d) { const to = showPage + d; showBlack = false; if (to >= doc.pages && showPage === doc.pages - 1 && d === 1) return stopShow(); showPage = Math.max(0, Math.min(doc.pages - 1, to)); }
    function stopShow() { if (!showing) return; showing = false; win.fullscreen = full; paper.goTo(showPage, 0); }

    // ── start page: expected by the file components ───────────────────────
    readonly property string dir: "/"
    readonly property bool inVirtual: true
    readonly property bool inTrash: false
    readonly property bool inStart: true
    readonly property bool writable: true
    readonly property real zoom: prefs.get("zoom")
    readonly property string viewMode: prefs.get("view")
    function setZoom(z) { prefs.set("zoom", Math.round(Math.max(0.7, Math.min(1.8, z)) * 10) / 10); }
    function setView(v) { prefs.set("view", v); }
    function navigate(p) {}
    function isStarred(p) { return (prefs.get("stars") || []).indexOf(p) >= 0; }
    function star(paths, on) { const l = (prefs.get("stars") || []).filter(p => paths.indexOf(p) < 0); prefs.set("stars", on ? paths.concat(l) : l); listing.build(); }
    function fetch(e, cb) { cb(e.path); }
    function openEntry(e) { openFile(e.path); }
    function click(e, button, mods, at) {
        refocus();
        if (button === Qt.RightButton) {
            if (!sel.has(e.path)) sel.only(e.path); else sel.focusPath = e.path;
            return menu.openAt(at.x, at.y, Menus.items(win));
        }
        if (button !== Qt.LeftButton) return;
        if (look.tapped && !mods) return look.tapped(e);
        if (mods & Qt.ControlModifier) sel.toggle(e.path);
        else if ((mods & Qt.ShiftModifier) && sel.anchor) sel.range(sel.anchor, e.path);
        else sel.only(e.path);
    }
    function move(where, extend) { const e = sel.move(where, extend); if (e) page.ensure(e.path); }
    function arranged() { if (!page) return; sel.refresh(page.flat); if (quick) quick.follow(); }
    onQueryChanged: listing.build()
    onTabChanged: { sel.only(""); if (page) page.view.contentY = 0; listing.build(); }
    function folderMenu() { return Menus.home(win); }
    function itemMenu() { return Menus.items(win); }
    function pageMenu(spot, over) { return Menus.page(win, spot, over); }
    function pagesMenu() { return Menus.pages(win); }
    function textMenu(p, edit) { cut.edit = edit; menu.openAt(p.x, p.y, Menus.text(win, edit)); }
    QtObject { id: cut; property var edit: null }
    function editText(what) { if (cut.edit) cut.edit[what](); }
    function keyboardMenu() {
        if (mode === "open") return menu.openAt(width / 2, height / 3, paged ? Menus.page(win, null, null) : Menus.more(win));
        const e = sel.byPath[sel.focusPath], on = e && sel.has(e.path), p = on ? page.middle(e) : page.mapToItem(null, 40, 40);
        menu.openAt(p.x, p.y, on ? Menus.items(win) : Menus.home(win));
    }

    // ── components ──────────────────────────────────────────────────────────
    Prefs {
        id: prefs
        path: win.stateDir + "/nakar/documents.json"
        defaults: ({ zoom: 1, view: "cards", night: false, side: "pages", stars: [], places: {}, inks: {}, thick: {}, textSize: 12, sign: null, wrap: true, letter: 15, preview: false })
    }
    Places { id: places; home: win.homeDir; trashDir: (Quickshell.env("XDG_DATA_HOME") || win.homeDir + "/.local/share") + "/Trash/files" }
    Engine { id: engine; command: args => win.nakar("files", ...args); onSaid: (t, bad) => win.say(t, bad); onWrote: listing.reload() }
    Worker { id: worker; command: args => win.nakar("documents", ...args) }
    Clip { id: clip; path: win.stateDir + "/nakar/files-clipboard.json" }
    Selection { id: sel }
    Doc { id: doc; app: win }
    Tool { id: tool; prefs: win.prefs }
    Shelf { id: listing; app: win }
    Drops { id: drops; app: win }
    Actions { id: actions; app: win; ask: ask }
    Chooser { id: chooser; bin: win.bin }
    readonly property alias prefs: prefs
    readonly property alias places: places
    readonly property alias engine: engine
    readonly property alias worker: worker
    readonly property alias clip: clip
    readonly property alias sel: sel
    readonly property alias doc: doc
    readonly property alias tool: tool
    readonly property alias listing: listing
    readonly property alias drops: drops
    readonly property alias actions: actions
    readonly property alias chooser: chooser
    readonly property alias menu: menu

    // ── menus, notifications, and keys ──────────────────────────────────────
    readonly property bool asking: menu.visible || ask.shown || unsaved.shown || change.shown || pad.shown
    function say(t, bad) { if (t) toast.show(t[0].toUpperCase() + t.slice(1), bad); }
    function refocus(first) { if (texted && writer && !asking) writer.focusText(); else keys.forceActiveFocus(); if (first && mode === "home" && !sel.count) move("home"); }
    function focusKeys() { keys.forceActiveFocus(); }
    function keyed(ev) { return KeyMap.handle(win, ev); }
    function focusSearch(t) { if (look) look.focusSearch(t); }
    function leave() {
        if (showing) stopShow();
        else if (draw && draw.writing) draw.close();
        else if (tool.name) tool.name = "";
        else if (paper && paper.hasSel) paper.clearSel();
        else if (paper && paper.held) paper.held = null;
        else if (doc.query) { doc.find("", 0); look.clearSearch(); }
        else if (arranging) { if (pageList.sel.length) pageList.sel = []; else arranging = false; }
        else if (marking) toggleMarking();
        else if (full) toggleFull();
        else if (mode === "home") { if (query) look.clearSearch(); else sel.clear(); }
    }

    IpcHandler {
        target: "documents"
        function open(p: string): void { win.openFile(p); }
        function act(order: string): void { win.actions.act(order); }
    }

    Item { id: keys; focus: true; Keys.onPressed: ev => ev.accepted = KeyMap.handle(win, ev) }
    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", {app: win})
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", {app: win})
        onLoaded: Qt.callLater(win.begin)
    }
    Menu { id: menu; behind: win.behind; onPicked: act => actions.act(act) }
    Ask { id: ask; onClosed: win.refocus() }
    SignPad { id: pad; app: win; onClosed: win.refocus() }
    Toast { id: toast; x: (win.look ? win.look.middleX : parent.width / 2) - width / 2; y: win.look ? win.look.toastY(height) : 0 }

    property bool begun: false
    function begin() {
        if (begun || !look) return;
        begun = true;
        const file = Quickshell.env("NAKAR_FILE");
        if (file) openFile(file); else { listing.build(); refocus(); }
    }
}
