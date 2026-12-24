//@ pragma AppId org.nakar.packages
import QtQuick
import Nakar.Parts
import Nakar.Files
import Quickshell
import Quickshell.Io
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "tactical" as Tactical     // Quickshell only knows folders imported here; the face is loaded on demand
import "nacre" as Nacre

// Packages: inspect archives, extract what you need, modify them, and create new ones. This file holds state and is
// shared across all themes; the UI lives in the face (`look`, tactical/ or nacre/). Pieces:
//   Bundle archive contents · Shelf what is shown · Make what will be compressed and how · Work jobs and undo
//   Taken items pulled out to view or drag · Drops drag and drop · Actions actions · KeyMap.js keys · Menus.js menus
AppWindow {
    id: win
    title: mode === "open" ? qsTr("%1 · Archives").arg(Format.baseName(pack.file)) : mode === "make" ? qsTr("New archive · Archives") : qsTr("Archives")
    implicitWidth: 1280; implicitHeight: 820

    // ── face: provided by the theme ───────────────────────────────────────
    // Provides: page (Field), quick, behind, focusSearch(t), middleX, and toastY
    readonly property var look: face.item
    readonly property var page: look ? look.page : null
    readonly property var quick: look ? look.quick : null
    readonly property Item behind: look ? look.behind : null
    readonly property bool nacre: Theme.face === "nacre"

    // ── state ───────────────────────────────────────────────────────────────
    property string mode: "home"                 // home: what to open · open: inside an archive · make: what will be compressed
    property bool converting: false              // with an archive open, create options: another format or another password
    readonly property bool making: mode === "make" || converting
    property string dir: "/"                     // current folder inside
    property string query: ""
    readonly property string takenDir: cacheDir + "/nakar/packages-view"
    readonly property string stamp: Date.now().toString(36)
    readonly property bool canUp: mode === "open" && dir !== "/"
    property var pendingSelect: null
    function navigate(p) {
        if (mode !== "open" || p === dir || !pack.kids[p]) return;
        sel.only(""); query = "";
        if (page) page.view.contentY = 0;
        dir = p;
        listing.build();
    }
    function up() { if (query) query = ""; else if (canUp) { const was = dir; navigate(Format.parent(dir)); sel.only(was); page.ensure(was); } }
    function back() { if (converting) converting = false; else if (query || canUp) up(); else if (mode !== "home") goHome(); }
    function go(m) { sel.only(""); query = ""; dir = "/"; converting = false; if (quick) quick.close(); mode = m; if (page) page.view.contentY = 0; }
    function goHome() {
        if (work.busy) return say(qsTr("Wait for the current operation to finish"), true);
        go("home"); pack.close(); work.forget(); work.last = null; taken.forget(); make.clear();
        listing.reload();
    }
    function openPackage(f) {
        if (work.busy) return say(qsTr("Wait for the current operation to finish"), true);
        go("open"); work.forget(); work.last = null; taken.forget();
        dest = "";
        pack.open(f);
        listing.build();
        engine.run(["isdir", f, homeDir], r => { if (r.file) Quickshell.execDetached(nakar("recent", "add", f, "packages")); });
        engine.run(["access", Format.parent(f)], r => { if (pack.file === f && r.ok && !r.writable) dest = places.xdg.DOWNLOAD; });
    }
    function makeWith(paths) {
        if (work.busy) return say(qsTr("Wait for the current operation to finish"), true);
        if (mode !== "make") { go("make"); pack.close(); work.last = null; make.clear(); }
        make.add(paths);
    }
    // one or more incoming files: if it is an archive, open it; otherwise compress them
    function receive(paths) {
        const one = paths.length === 1 && Kinds.of(Format.ext(paths[0])) === "archive";
        if (one) openPackage(paths[0]); else makeWith(paths);
    }
    // archive changed on disk: reload without moving
    function changed() {
        const keep = sel.paths;
        taken.copies = {};
        pack.load(() => { while (dir !== "/" && !pack.kids[dir]) dir = Format.parent(dir); if (!pendingSelect) pendingSelect = keep; });
    }

    // ── extract destination ─────────────────────────────────────────────────
    property string dest: ""                     // "": next to the archive
    readonly property string target: dest || pack.folder
    readonly property int tops: sel.count || (pack.info ? pack.info.tops.length : 0)
    readonly property bool wraps: prefs.get("smart") && tops > 1          // extracts into a folder named after the archive
    function setDest(p) {
        dest = p === pack.folder ? "" : p;
        if (dest && !places.byPath[p]) prefs.set("dests", [p].concat(prefs.get("dests").filter(x => x !== p)).slice(0, 3));
    }

    // ── view options ────────────────────────────────────────────────────────
    readonly property string sort: mode === "home" ? "date-desc" : prefs.get("sort")
    readonly property string viewMode: mode === "home" ? "cards" : prefs.get("view")
    readonly property real zoom: prefs.get("zoom")
    readonly property bool detailed: prefs.get("details")
    function setSort(s) { prefs.set("sort", s); say(qsTr("Sort: %1").arg(Menus.sortLabel(s))); }
    function setView(v) { prefs.set("view", v); }
    function setZoom(z) { prefs.set("zoom", Math.round(Math.max(0.7, Math.min(1.8, z)) * 10) / 10); }
    function sortByColumn(k) { const by = sort.replace("-desc", ""); setSort(by === k ? (sort.endsWith("-desc") ? k : k + "-desc") : k === "date" || k === "size" ? k + "-desc" : k); }

    // ── view properties expected by the file components ─────────────────────
    readonly property bool inVirtual: mode === "home"
    readonly property bool inTrash: false
    readonly property bool inStart: mode === "home"
    readonly property bool writable: mode !== "open" || pack.canEdit
    readonly property var crumbs: {
        const out = [{ label: mode === "open" ? pack.name : mode === "make" ? qsTr("New archive") : qsTr("Archives"), path: "/" }];
        let at = "";
        if (mode === "open") dir.split("/").filter(s => s).forEach(s => { at += "/" + s; out.push({ label: s, path: at }); });
        return out;
    }
    readonly property string statusText: sel.count ? Format.plural(sel.count, qsTr("selected"), qsTr("selected", "plural")) + (chosenBytes ? "  ·  " + Format.human(chosenBytes) : "")
        : mode === "make" ? make.summary : mode === "open" && !pack.info ? (pack.loading ? qsTr("Opening…") : pack.errorCode === "password" ? qsTr("Password protected") : qsTr("Can't open")) : Format.plural(listing.total, listing.query ? qsTr("result") : qsTr("item"), listing.query ? qsTr("results") : qsTr("items"))
    readonly property real chosenBytes: sel.entries.reduce((n, e) => n + (e.isDir ? e.bytes || 0 : e.size), 0)
    function isStarred(p) { return false; }
    function fetch(e, cb) { if (mode === "open") taken.one(e, cb); else cb(e.path); }
    function openEntry(e) {
        if (mode === "home") openPackage(e.path);
        else if (mode === "make") { if (!e.isDir) engine.run(["open", e.path], r => { if (!r.ok) say(r.msg, true); }); }
        else if (e.isDir) navigate(e.path);
        else taken.open(e);
    }
    function click(e, button, mods, at) {
        refocus();
        if (button === Qt.RightButton) {
            if (!sel.has(e.path)) sel.only(e.path); else sel.focusPath = e.path;
            return menu.openAt(at.x, at.y, itemMenu());
        }
        if (button !== Qt.LeftButton) return;
        if (look.tapped && !mods) return look.tapped(e);       // some faces open on a single click
        if (mods & Qt.ControlModifier) sel.toggle(e.path);
        else if ((mods & Qt.ShiftModifier) && sel.anchor) sel.range(sel.anchor, e.path);
        else sel.only(e.path);
    }
    function move(where, extend) { const e = sel.move(where, extend); if (e) page.ensure(e.path); }
    function arranged() {
        if (!page) return;
        sel.refresh(page.flat);
        const list = pendingSelect ? [].concat(pendingSelect) : [];
        if (list.length && listing.ready) { const now = list.filter(p => sel.byPath[p]); pendingSelect = null; if (now.length) { sel.set(now); sel.focusPath = sel.anchor = now[0]; page.ensure(now[0]); } }
        if (quick) quick.follow();
    }
    onQueryChanged: listing.build()
    onSortChanged: listing.build()

    // ── components ──────────────────────────────────────────────────────────
    Prefs {
        id: prefs
        path: win.stateDir + "/nakar/packages.json"
        defaults: ({ sort: "name", view: "cards", zoom: 1, details: true, smart: true, rule: "ask", openAfter: false, trashAfter: false, dests: [], format: "zip", level: 3, encryptNames: true, junk: true, verify: false })
    }
    Places { id: placesReal; home: win.homeDir; trashDir: (Quickshell.env("XDG_DATA_HOME") || win.homeDir + "/.local/share") + "/Trash/files" }
    // inside an archive no folder is a standard one
    readonly property var places: ({ byPath: mode === "open" ? {} : placesReal.byPath, xdg: placesReal.xdg, label: p => placesReal.label(p), icon: p => placesReal.icon(p), all: placesReal })
    Engine { id: engine; command: args => win.nakar("files", ...args); onSaid: (t, bad) => win.say(t, bad) }
    Worker { id: worker; command: args => win.nakar("packages", ...args) }
    Clip { id: clip; path: win.stateDir + "/nakar/files-clipboard.json" }
    Selection { id: sel }
    Bundle { id: pack; app: win; onLoaded: listing.build() }
    Make { id: make; app: win; onItemsChanged: listing.build() }
    Shelf { id: listing; app: win }
    Taken { id: taken; app: win }
    Drops { id: drops; app: win }
    Work { id: work; app: win; ask: ask; clash: clash }
    Actions { id: actions; app: win; ask: ask }
    Chooser { id: chooser; bin: win.bin }
    readonly property alias prefs: prefs
    readonly property alias engine: engine
    readonly property alias worker: worker
    readonly property alias clip: clip
    readonly property alias sel: sel
    readonly property alias pack: pack
    readonly property alias make: make
    readonly property alias listing: listing
    readonly property alias taken: taken
    readonly property alias drops: drops
    readonly property alias work: work
    readonly property alias actions: actions
    readonly property alias chooser: chooser
    readonly property alias menu: menu
    readonly property alias clash: clash

    // ── menus, notifications, and keys ──────────────────────────────────────
    function itemMenu() { return Menus.items(win); }
    function folderMenu() { return Menus.folder(win); }
    function keyboardMenu() {
        const e = sel.byPath[sel.focusPath], on = e && sel.has(e.path), p = on ? page.middle(e) : page.mapToItem(null, 40, 40);
        menu.openAt(p.x, p.y, on ? itemMenu() : folderMenu());
    }
    readonly property bool asking: menu.visible || ask.shown || clash.shown
    function say(t, bad) { if (t) toast.show(t[0].toUpperCase() + t.slice(1), bad); }
    function refocus(first) { keys.forceActiveFocus(); if (first && !sel.count) move("home"); }
    function focusSearch(t) { if (mode === "open" && !pack.trouble) look.focusSearch(t); }
    function leave() {
        if (work.busy) work.cancel();
        else if (converting) converting = false;
        else if (query) query = "";
        else if (sel.count) sel.clear();
        else if (work.last) work.last = null;
        else if (canUp) up();
    }
    readonly property var emptyText: mode === "make" ? [qsTr("NOTHING TO COMPRESS"), qsTr("Drop files or folders here, or choose them")]
        : mode === "home" ? ["", ""]
        : pack.loading ? [qsTr("OPENING…"), ""] : pack.trouble ? pack.trouble
        : listing.query ? [qsTr("NO RESULTS"), qsTr("Nothing matches that name in the archive")]
        : [qsTr("Empty folder"), pack.canEdit ? qsTr("Drop files here to add them") : ""]

    IpcHandler {
        target: "packages"
        function open(p: string): void { win.openPackage(p); }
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
    Clash { id: clash; onClosed: win.refocus() }
    Toast { id: toast; x: (win.look ? win.look.middleX : parent.width / 2) - width / 2; y: win.look ? win.look.toastY(height) : 0 }

    property bool begun: false
    function begin() {
        if (begun || !look) return;
        begun = true;
        worker.run(["clean"], { days: 2 });
        const file = Quickshell.env("NAKAR_FILE");
        if (Quickshell.env("NAKAR_WITH")) return given.path = Quickshell.env("NAKAR_WITH");
        if (!file) return listing.build();
        engine.run(["isdir", file, homeDir], r => r.ok ? makeWith([r.path]) : openPackage(r.path || file));
    }
    // incoming items to compress: a list in a temp file no longer needed afterward
    FileView {
        id: given
        printErrors: false
        onLoaded: { let l = []; try { l = JSON.parse(text()); } catch (e) {} Quickshell.execDetached(["rm", "-f", "--", path]); if (l.length) win.makeWith(l); else win.listing.build(); }
        onLoadFailed: win.listing.build()
    }
}
