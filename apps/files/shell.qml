//@ pragma AppId org.nakar.files
import QtQuick
import Nakar.Parts
import Nakar.Files
import Quickshell
import Quickshell.Io
import "KeyMap.js" as KeyMap
import "Menus.js" as Menus
import "tactical" as Tactical     // Quickshell only knows folders imported here; the face is loaded on demand
import "nacre" as Nacre

// Collection: file manager. This file holds state (tabs, history, sort, and view per folder) and is shared across
// all themes; the UI lives in the face (`look`, tactical/ or nacre/). Pieces:
//   Listing contents · Field layout · Selection selected items · Actions commands · Drops drag and drop
//   Engine backend (`nakar files`) · Undo undo · Clip clipboard · Places, Drives places and drives
//   Picker "Open..." and "Save as..." from other apps · KeyMap.js keys · Menus.js menus
AppWindow {
    id: win
    title: picker.active ? qsTr("%1 · %2 · Files").arg(picker.heading, places.label(dir)) : qsTr("%1 · Files").arg(places.label(dir))
    implicitWidth: 1400; implicitHeight: 860

    // ── face: provided by the theme ───────────────────────────────────────
    // Provides: page (Field, or equivalent), quick, behind, editing, focusSearch(t), editPath(), openSort(), corner, and toastY
    readonly property var look: face.item
    readonly property var page: look ? look.page : null
    readonly property var quick: look ? look.quick : null
    property string query: ""                    // what is searched here

    // ── position ────────────────────────────────────────────────────────────
    readonly property string trashDir: (Quickshell.env("XDG_DATA_HOME") || homeDir + "/.local/share") + "/Trash/files"
    property string dir: ""
    property var hist: []
    property int pos: -1
    function isVirtual(p) { return p === places.recent || p === places.starred || p === places.start; }
    readonly property bool nacre: Theme.face === "nacre"
    readonly property string startDir: nacre ? places.start : homeDir     // where it opens
    readonly property bool inStart: dir === places.start
    readonly property bool inVirtual: isVirtual(dir)
    readonly property bool inTrash: dir === trashDir
    readonly property bool writable: dir !== "" && !inVirtual && !inTrash && listing.readable && listing.writable
    readonly property bool canUp: dir !== "/" && !inVirtual && !inTrash
    readonly property bool canFav: !!dir && !inVirtual && !inTrash && !places.byPath[dir]
    readonly property bool canPaste: writable && clip.paths.length > 0
    property var pendingSelect: null             // path (or paths) to select as soon as they appear

    function navigate(p, keep) {
        if (!p) return;
        if (p.length > 1) p = p.replace(/\/+$/, "") || "/";
        if (drawer) open = false;
        if (p === dir) return;
        if (!keep) { hist = hist.slice(0, pos + 1).concat([p]).slice(-100); pos = hist.length - 1; }
        sel.only("");
        query = "";
        page.view.contentY = 0;
        dir = p;
    }
    function step(d) { if (hist[pos + d] === undefined) return; if (d < 0) pendingSelect = dir; pos += d; navigate(hist[pos], true); }
    function back() { step(-1); }
    function forward() { step(1); }
    function up() { if (canUp) { pendingSelect = dir; navigate(Format.parent(dir)); } }
    // a typed or received path: a folder opens; a file opens its parent folder with it selected
    function openPath(t, fallback) {
        t = String(t).trim();
        if (t.startsWith("file://")) t = Format.fromUrl(t);
        if (isVirtual(t)) navigate(t);
        else if (t) engine.run(["isdir", t, inVirtual || !dir ? homeDir : dir], r => {
            if (r.ok) navigate(r.path);
            else if (r.file) {
                const d = Format.parent(r.path);
                if (d === dir) { sel.only(r.path); page.ensure(r.path); } else { pendingSelect = r.path; navigate(d); }
            }
            else if (fallback) navigate(fallback); else say(r.msg, true);
        });
        refocus();
    }
    function openEntry(e) {
        if (e.broken) return say(qsTr("\"%1\" is a broken link: it points to \"%2\", which does not exist").arg(e.name, e.target), true);
        if (inTrash) return say(qsTr("It's in Trash: restore it to open it"));
        if (e.isDir) navigate(e.path); else if (picker.active) picker.take(e); else actions.openFiles([e.path]);
    }
    readonly property var crumbs: {
        if (inVirtual || inTrash || !dir) return [{ label: places.label(dir), path: dir }];
        const mine = dir === homeDir || dir.startsWith(homeDir + "/"), out = [mine ? { label: places.label(homeDir), path: homeDir } : { label: qsTr("Computer"), path: "/" }];
        let at = mine ? homeDir : "";
        dir.slice(at.length).split("/").filter(s => s).forEach(s => { at += "/" + s; out.push({ label: places.label(at), path: at }); });
        return out;
    }

    // ── tabs: one is visible; the others keep their location, history, selection, and search ──
    property var tabs: [{}]
    property int cur: 0
    property var closedTabs: []
    property var landing: null                   // what to restore once the tab's folder loads
    readonly property var tabItems: tabs.map((t, i) => { const d = i === cur ? dir : t.dir; return { label: places.label(d), icon: places.icon(d) }; })
    function snap() { return { dir: dir, hist: hist, pos: pos, sel: sel.paths, focus: sel.focusPath, y: page.view.contentY, query: listing.query }; }
    function keepTab() { const a = tabs.slice(); a[cur] = snap(); tabs = a; }
    function showTab(i) {
        const t = tabs[i], same = t.dir === dir;
        cur = i; quick.close();
        hist = t.hist; pos = t.pos;
        navigate(t.dir, true);
        query = t.query;
        landing = t;
        if (same) land();
    }
    function land() {
        const t = landing;
        if (!t || t.dir !== dir || !listing.ready) return;
        landing = null;
        sel.set(t.sel.filter(p => sel.byPath[p]));
        sel.focusPath = sel.byPath[t.focus] ? t.focus : ""; sel.anchor = sel.focusPath;
        page.scrollTo(t.y);
    }
    function addTab(t) { keepTab(); tabs = tabs.concat([t]); showTab(tabs.length - 1); }
    function newTab(p) { addTab({ dir: p, hist: [p], pos: 0, sel: [], focus: "", y: 0, query: "" }); }
    function selectTab(i) { if (i !== cur && i >= 0 && i < tabs.length) { keepTab(); showTab(i); } }
    function stepTab(d) { selectTab((cur + d + tabs.length) % tabs.length); }
    function closeTab(i) {
        if (tabs.length === 1) return Qt.quit();
        closedTabs = closedTabs.concat([i === cur ? snap() : tabs[i]]).slice(-20);
        tabs = tabs.filter((t, k) => k !== i);
        if (i === cur) showTab(Math.min(i, tabs.length - 1)); else if (i < cur) cur--;
    }
    function reopenTab() {
        if (!closedTabs.length) return say(qsTr("No closed tabs to reopen"));
        const t = closedTabs[closedTabs.length - 1];
        closedTabs = closedTabs.slice(0, -1);
        addTab(t);
    }

    // ── view options: each folder remembers its sort and view; Downloads defaults to newest first ──
    readonly property string sort: { prefs.data; return prefs.folder(dir, "sort") || (dir === places.xdg.DOWNLOAD ? "date-desc" : prefs.get("sort")); }
    // cards | list | columns. Columns require a real folder and a wide window
    readonly property string viewMode: {
        prefs.data;
        const v = prefs.folder(dir, "view") || prefs.get("view");
        return v !== "columns" ? v : !nacre || inStart ? "cards" : inVirtual || inTrash || width < 760 ? "list" : v;
    }
    readonly property bool listView: viewMode === "list"
    readonly property bool grouped: !nacre || prefs.get("grouped")
    readonly property real zoom: prefs.get("zoom")
    property bool showHidden: false
    function setSort(s) { prefs.setFolder(dir, "sort", s); say(qsTr("Sort: %1").arg(Menus.sortLabel(s))); }
    readonly property var viewNames: ({ cards: nacre ? qsTr("Icon view") : qsTr("Card view"), list: qsTr("List view"), columns: qsTr("Column view") })
    function setView(v) { if (v !== viewMode) { prefs.setFolder(dir, "view", v); say(viewNames[viewMode]); } }
    function nextView() { const all = nacre ? ["cards", "list", "columns"] : ["cards", "list"]; setView(all[(all.indexOf(viewMode) + 1) % all.length]); }
    function setZoom(z) { prefs.set("zoom", Math.round(Math.max(0.7, Math.min(1.8, z)) * 10) / 10); }
    function setHidden(on) { showHidden = on; say(on ? qsTr("Hidden files shown") : qsTr("Hidden files hidden")); }
    function sortByColumn(k) {
        const by = sort.replace("-desc", "");
        setSort(by === k ? (sort.endsWith("-desc") ? k : k + "-desc") : k === "date" || k === "size" ? k + "-desc" : k);
    }
    function useEverywhere() {
        const s = sort, v = viewMode;
        prefs.set("folders", {}); prefs.set("sort", s); prefs.set("view", v);
        if (dir === places.xdg.DOWNLOAD) prefs.setFolder(dir, "sort", s);
        say(qsTr("All folders will use this view"));
    }

    // ── starred items and folder sizes ──────────────────────────────────────
    readonly property var stars: prefs.get("stars")
    readonly property var starred: { const m = {}; stars.forEach(p => m[p] = true); return m; }
    function isStarred(p) { return starred[p] === true; }
    onStarsChanged: if (dir === places.starred) listing.listSoon()
    function renamed(from, to) { if (isStarred(from)) prefs.set("stars", stars.map(p => p === from ? to : p)); }
    property var infos: ({})                     // folder -> size on disk, computed in the background
    property var asked: ({})
    function measure(p) {
        if (asked[p]) return;
        asked[p] = true;
        engine.run(["info", p], r => { const m = Object.assign({}, infos); m[p] = r; infos = m; });
    }
    Timer { id: settle; interval: 250; onTriggered: { const e = sel.one; if (e && e.isDir) win.measure(e.path); if (e) listing.askThumbs([e]); } }

    // ── components ──────────────────────────────────────────────────────────
    Prefs {
        id: prefs
        path: win.stateDir + "/nakar/files.json"
        defaults: ({ sort: "name", view: "cards", zoom: 1, nav: true, navW: 240, details: true, grouped: false, stars: [], folders: {}, folded: {}, progX: -1, progY: -1 })
    }
    Places { id: places; home: win.homeDir; trashDir: win.trashDir; landing: win.nacre }
    Engine {
        id: engine
        command: args => win.nakar("files", ...args)
        onSaid: (t, bad) => win.say(t, bad)
        onBusy: t => toast.hold(t)
        onIdle: toast.release()
        onWrote: { win.infos = ({}); win.asked = ({}); settle.restart(); listing.listSoon(); }
    }
    Drives { id: drives; engine: engine; dir: win.dir; onOpened: p => win.navigate(p); onFailed: m => win.say(m, true) }
    Clip { id: clip; path: win.stateDir + "/nakar/files-clipboard.json" }
    Selection { id: sel; onOneChanged: settle.restart() }
    Undo { id: undo; app: win }
    function trashPaths(paths, cb) { actions.toTrash(paths, cb); }        // for Undo
    function run(args, cb) { engine.run(args, cb); }
    Listing {
        id: listing
        app: win; engine: engine; query: win.query
        sort: win.sort; rows: win.viewMode !== "cards"; flow: !win.grouped; showHidden: win.showHidden
        onGone: (p, to) => { win.say(/^\/(run\/media|media|mnt)\//.test(p) ? qsTr("“%1” was disconnected").arg(win.places.label(p)) : qsTr("“%1” no longer exists").arg(win.places.label(p)), true); win.navigate(to); }
    }
    Actions { id: actions; app: win; ask: ask; conflict: conflict; batch: batch; props: props; space: space }
    Drops { id: drops; app: win }
    Picker { id: picker; app: win }
    readonly property alias prefs: prefs
    readonly property alias places: places
    readonly property alias engine: engine
    readonly property alias drives: drives
    readonly property alias clip: clip
    readonly property alias sel: sel
    readonly property alias undo: undo
    readonly property alias listing: listing
    readonly property alias actions: actions
    readonly property alias drops: drops
    readonly property alias picker: picker
    readonly property alias menu: menu

    // ── elegir ──────────────────────────────────────────────────────────────
    function click(e, button, mods, at) {
        refocus();
        if (button === Qt.MiddleButton) { if (e.isDir) newTab(e.path); return; }
        if (button === Qt.RightButton) {
            if (!sel.has(e.path)) sel.only(e.path); else sel.focusPath = e.path;
            return menu.openAt(at.x, at.y, itemMenu());
        }
        if (mods & Qt.ControlModifier) sel.toggle(e.path);
        else if ((mods & Qt.ShiftModifier) && sel.anchor) sel.range(sel.anchor, e.path);
        else if (viewMode === "columns" && e.isDir) navigate(e.path);
        else sel.only(e.path);
    }
    // in column view, -> enters the folder and <- goes back
    property bool enterFirst: false
    function move(where, extend) {
        if (viewMode === "columns" && !extend && (where === "right" || where === "left")) {
            if (where === "left") up(); else if (sel.one && sel.one.isDir) { enterFirst = true; navigate(sel.one.path); }
            return;
        }
        step1(where, extend);
    }
    function step1(where, extend) { const e = sel.move(where, extend); if (e) page.ensure(e.path); }
    // when the page reflows
    function arranged() {
        if (!page) return;
        sel.refresh(page.flat);
        const list = pendingSelect ? [].concat(pendingSelect) : [], now = list.filter(p => sel.byPath[p]);
        if (now.length && now.length === list.length) { pendingSelect = null; sel.set(now); sel.focusPath = sel.anchor = now[0]; page.ensure(now[0]); }
        if (enterFirst && listing.ready) { enterFirst = false; if (!sel.count && page.flat.length) sel.only(page.flat[0].path); }
        land();
        if (quick) quick.follow();
    }

    // ── menus and notifications ─────────────────────────────────────────────
    function itemMenu() { return Menus.items(win); }
    function folderMenu() { return Menus.folder(win); }
    function placeMenu(p) { return Menus.place(win, p); }
    function sortMenu() { return Menus.sort(sort); }
    function keyboardMenu() {
        const e = sel.byPath[sel.focusPath], on = e && sel.has(e.path), p = on ? page.middle(e) : page.mapToItem(null, 40, 40);
        menu.openAt(p.x, p.y, on ? itemMenu() : folderMenu());
    }
    readonly property bool busy: menu.visible || ask.shown || conflict.shown || batch.shown || props.shown || space.shown || (!!look && look.editing)
    function say(t, bad) { if (t) toast.show(t[0].toUpperCase() + t.slice(1), bad); }
    function refocus(first) { keys.forceActiveFocus(); if (first && !sel.count) move("home"); }
    function focusSearch(t) { look.focusSearch(t); }
    function editPath() { look.editPath(); }
    function leave() { if (drawer && open) open = false; else if (query) query = ""; else if (sel.count || !picker.active) sel.clear(); else picker.cancel(); }
    readonly property string statusText: [Format.plural(listing.total, qsTr("item"), qsTr("items")), sel.count ? Format.plural(sel.count, qsTr("selected"), qsTr("selected", "plural")) : "",
        clip.paths.length ? (clip.mode === "cut" ? qsTr("%1 to move").arg(clip.paths.length) : Format.plural(clip.paths.length, qsTr("1 copied"), qsTr("%1 copied"))) : "",
        drives.current && !inVirtual && !inTrash ? qsTr("%1 free").arg(Format.human(drives.current.free)) : ""].filter(s => s).join("  ·  ")
    readonly property var emptyText: {
        if (!listing.readable) return [qsTr("NO PERMISSION"), qsTr("You don't have permission to view this folder")];
        if (listing.query) return listing.searching ? [qsTr("SEARCHING…"), qsTr("Searching for \"%1\", including subfolders").arg(listing.query)] : [qsTr("NO RESULTS"), qsTr("Nothing matches \"%1\"").arg(listing.query)];
        if (inTrash) return [qsTr("TRASH IS EMPTY"), qsTr("Items you delete will appear here")];
        if (dir === places.recent || inStart) return [qsTr("NOTHING RECENT"), qsTr("Files you open will appear here")];
        if (dir === places.starred) return [qsTr("NOTHING STARRED"), qsTr("Right-click a file → Star, or drag it to \"Starred\"")];
        return [qsTr("Empty folder"), qsTr("Drop something here, or right-click to create a folder")];
    }

    // ── sidebar: docked when it fits; overlays in a narrow window ──
    readonly property bool drawer: width < 900
    property bool open: false
    property real navW: prefs.get("navW")
    readonly property bool navShown: drawer ? open : prefs.get("nav")
    function toggleNav() { if (drawer) open = !open; else prefs.set("nav", !prefs.get("nav")); }

    IpcHandler {
        target: "files"
        function open(p: string): void { win.openPath(p); }
        function tab(p: string): void { win.newTab(p); }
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
    readonly property Item behind: look ? look.behind : null
    // these blur what is behind them: placed outside `root`
    Transfers { app: win; behind: win.behind; home: win.look ? win.look.corner : Qt.point(width - 18, height - 60) }
    Menu { id: menu; behind: win.behind; onPicked: act => actions.act(act) }
    Ask { id: ask; onClosed: win.refocus() }
    Conflict { id: conflict; onClosed: win.refocus() }
    BatchRename { id: batch; app: win; onClosed: win.refocus() }
    Props { id: props; app: win; onClosed: win.refocus() }
    Space { id: space; app: win; onClosed: win.refocus() }
    Toast { id: toast; x: (win.look ? win.look.middleX : parent.width / 2) - width / 2; y: win.look ? win.look.toastY(height) : 0 }

    property bool begun: false
    function begin() {
        if (begun || !look) return;
        begun = true;
        openPath(Quickshell.env("NAKAR_FILE") || (picker.active ? homeDir : startDir), homeDir);
        if (Quickshell.env("NAKAR_PROPERTIES") === "1") first.start();
    }
    // opened to inspect a file's properties
    Timer { id: first; interval: 100; repeat: true; onTriggered: if (sel.one || (listing.ready && !pendingSelect)) { stop(); actions.act(sel.one ? "props" : "folderProps"); } }
}
