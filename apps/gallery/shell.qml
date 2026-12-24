//@ pragma AppId org.nakar.gallery
import QtQuick
import Nakar.Parts
import Qt.labs.folderlistmodel
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "Media.js" as Media
import "tactical" as Tactical     // Quickshell only knows folders imported here; the face is loaded on demand
import "nacre" as Nacre

// Gallery: photos and videos. With a file it opens the viewer and browses its folder; otherwise, the front page (Home).
// Top: header and title tinted by media kind (TitleMark). Bottom-left: actions and folder thumbnails
// (Actions); bottom-right: primary button, crop a photo or set a video as wallpaper.
// Keys: <- -> step · Space pause · + - 0 1 zoom · Ctrl+C copy · E crop and draw · R / Shift+R rotate ·
// H / V flip · D favorite (Shift+D: favorites only) · O sort · I info · P slideshow · W wallpaper ·
// F2 rename · Del to trash · Ctrl+Z undo · F fullscreen · Esc back or close.
// This file holds state, actions, keys, and layout; components live alongside it and in Nakar.Parts.
AppWindow {
    id: win
    title: home ? qsTr("Gallery · Home") : cur ? qsTr("Gallery · %1").arg(cur.name) : qsTr("Gallery")
    implicitWidth: 1480
    implicitHeight: 900
    property string startFile: Quickshell.env("NAKAR_FILE") || ""
    property string dir: startFile.substring(0, startFile.lastIndexOf("/"))
    // no file given (Super+G, the launcher): start on the store-like front page (Home.qml)
    property bool home: startFile === ""
    property bool fromHome: false   // the viewer was opened from the front page: Esc goes back to it
    property string want: Quickshell.env("NAKAR_FILE") || ""   // the file asked for, shown once the folder is read
    // the list it was opened from (library, album, search). Without it, the viewer browses the folder
    property var pool: null
    function openIn(list, p) {
        want = p; pool = list; startFile = p;
        fromHome = true; home = false;
        syncList();
    }
    // drop items that are gone without waiting for the library to notice
    function forget(paths) { if (pool) { pool = pool.filter(it => paths.indexOf(it.path) < 0); syncList(); } }
    function openFile(p) {
        pool = null;
        want = p;
        startFile = p;
        fromHome = true;
        home = false;
        const d = p.substring(0, p.lastIndexOf("/"));
        if (d === dir && folder.status === FolderListModel.Ready) syncList(); else dir = d;
    }
    function goHome() { stopShow(); if (full) toggleFull(); home = true; }
    // `qs ipc --pid <pid> call galeria open <file>` / `home`
    IpcHandler {
        target: "gallery"
        function open(p: string): void { win.openFile(p); }
        function home(): void { win.goHome(); }
    }
    // for Home.qml
    function isVideo(p) { return Media.isVideo(p); }
    function human(b) { return Format.human(b); }

    // ── the folder ──────────────────────────────────────────────────────────
    FolderListModel {
        id: folder
        // with no file, a folder that does not exist: an empty one would read the working directory
        folder: Format.url(win.dir || "/nonexistent-valorant-media")
        showDirs: false
        showHidden: false
        caseSensitive: false        // "Photo.Jpg" too
        // screenshots newest first (their names mix local and UTC stamps); the rest by name
        sortField: win.order === "name" ? FolderListModel.Name : FolderListModel.Time
        sortReversed: win.order === "old"
        nameFilters: Media.imageExt.concat(Media.videoExt).map(e => "*." + e)
        onStatusChanged: if (status === FolderListModel.Ready) win.syncList()
        onCountChanged: if (status === FolderListModel.Ready) win.syncList()
    }
    readonly property bool byTime: /\/Screenshots$/.test(dir) || Media.isShot(startFile)
    // the folder's order: "name", "new" (newest first) or "old"; until the user picks one,
    // screenshots by date and the rest by name. Her pick is kept (~/.local/state/nakar/gallery.json)
    readonly property string order: prefs.order || (byTime ? "new" : "name")
    readonly property var orderNames: ({ name: qsTr("by name"), "new": qsTr("NEWEST FIRST"), old: qsTr("OLDEST FIRST") })
    // FAVORITES: paths the user marked (D, star diamond, star by the title), newest first; a gold
    // star on their swatch, "FAVORITES ONLY" narrows the folder to them, the front page has their row
    readonly property var favs: prefs.favs
    function isFav(p) { return favs.indexOf(p) >= 0; }
    property bool onlyFavs: false
    property int favHere: 0           // favourites in this folder (whatever is shown)
    function toggleFav() {
        if (!cur) return;
        const f = favs.slice(), i = f.indexOf(cur.path);
        if (i >= 0) f.splice(i, 1); else f.unshift(cur.path);
        prefs.favs = f;
        say(i >= 0 ? qsTr("REMOVED FROM FAVORITES") : qsTr("ADDED TO FAVORITES"));
        syncList();
    }
    function toggleOnlyFavs() {
        if (!onlyFavs && !favHere) { say(qsTr("No favorites in this folder")); return; }
        onlyFavs = !onlyFavs;
        syncList();
    }
    readonly property alias prefs: prefs
    function setFav(paths, on) {
        const rest = favs.filter(p => paths.indexOf(p) < 0);
        prefs.favs = on ? paths.concat(rest) : rest;
        if (!home) syncList();
    }
    function cycleOrder() {
        prefs.order = order === "name" ? "new" : order === "new" ? "old" : "name";
        say(qsTr("Sorted %1").arg(orderNames[prefs.order]));
    }
    FileView {
        id: prefsFile
        path: win.stateDir + "/nakar/gallery.json"
        blockLoading: true
        printErrors: false
        onAdapterUpdated: writeAdapter()
        onLoadFailed: err => { if (err === FileViewError.FileNotFound) writeAdapter(); }
        JsonAdapter { id: prefs; property string order: ""; property var favs: []; property var albums: []; property int zoom: 2; property real volume: 0.8; property var seen: ({}) }
    }
    property var items: []          // { path, name, size, time (ms), video, shot }
    property int index: 0
    readonly property var cur: items.length ? items[Math.max(0, Math.min(index, items.length - 1))] : null
    function entry(path, name, size, time) { return { path: path, name: name, size: size, time: time, video: Media.isVideo(path), shot: Media.isShot(path) }; }
    function syncList() {
        if (!dir && !pool) return;
        let out = pool ? pool.slice() : [];
        if (!pool) for (let i = 0; i < folder.count; i++)
            out.push(entry(folder.get(i, "filePath"), folder.get(i, "fileName"), folder.get(i, "fileSize"), folder.get(i, "fileModified").getTime()));
        // a turn being saved takes the picture out of the folder for a moment (old one to the bin, new one
        // in): wait for it to be back instead of stepping to the next file (a key pressed in that gap was
        // lost); the turn's end reads the folder again anyway
        if (turner.busy && !out.some(it => it.path === turner.path)) return;
        // the picture being saved over leaves the folder for a moment (nakar photo edit): stay on it
        const asked = want, keep = asked || (editor.running ? editor.path : turner.busy ? turner.path : cur ? cur.path : "");
        want = "";
        const was = index;
        let i = out.findIndex(it => it.path === keep);
        // asked for but left out by the folder's filter (hidden, or an extension it does not know): it goes first
        if (i < 0 && asked && !pool) { out.unshift(entry(asked, Format.baseName(asked), undefined, 0)); i = 0; }
        // only the favourites: a file asked for that is not one (or none left) turns it off
        favHere = out.filter(it => isFav(it.path)).length;
        if (onlyFavs && (pool || !favHere || (asked && !isFav(asked)))) onlyFavs = false;
        if (onlyFavs) {
            const shown = out[Math.max(0, i)];
            out = out.filter(it => isFav(it.path));
            i = shown ? out.findIndex(it => it.path === shown.path) : -1;
            if (i < 0 && keep) { const j = out.findIndex(it => it.path === keep); if (j >= 0) i = j; }
        }
        items = out;
        // the shown file was deleted: stay in its place, on the one that followed it
        index = i >= 0 ? i : Math.max(0, Math.min(was, out.length - 1));
        if (look) look.center();
        if (!pool) thumbsFor(dir);
    }
    function go(d) { if (items.length) index = (index + d + items.length) % items.length; }
    onCurChanged: { copied = false; if (showing && !showPaused) slideTimer.restart(); }

    // ── SLIDESHOW (P): full screen, the folder round and round, a photo every slideSecs seconds (a
    // video for its length, 5 s to 1 min). Space pauses, <- -> move by hand, ↑ ↓ faster / slower,
    // Esc or P end it on the file you are on. The screen neither dims nor locks meanwhile.
    property bool showing: false
    property bool showPaused: false
    property bool showMadeFull: false
    property int slideSecs: 5
    readonly property int slideMs: cur && cur.video && stage && stage.duration > 0 ? Math.max(5000, Math.min(60000, stage.duration)) : slideSecs * 1000
    onSlideMsChanged: if (showing && !showPaused) slideTimer.restart()
    Timer { id: slideTimer; interval: win.slideMs; onTriggered: win.go(1) }
    function startShow() {
        if (home || !cur) return;
        if (items.length < 2) { say(qsTr("Only one file in this folder")); return; }
        showing = true; showPaused = false;
        showMadeFull = !full;
        if (!full) toggleFull();
        slideTimer.restart();
        look.wakeNote();
    }
    function stopShow() {
        if (!showing) return;
        showing = false; showPaused = false;
        slideTimer.stop();
        if (showMadeFull && full) toggleFull();
        showMadeFull = false;
        say(qsTr("Slideshow ended"));
    }
    function pauseShow() {
        showPaused = !showPaused;
        if (cur && cur.video && win.stage.playing === showPaused) win.stage.togglePlay();
        if (showPaused) slideTimer.stop(); else slideTimer.restart();
        look.wakeNote();
    }
    function showStep(d) { go(d); look.wakeNote(); }
    function showSpeed(d) { slideSecs = Math.max(2, Math.min(30, slideSecs + d)); look.wakeNote(); }
    onItemsChanged: if (showing && items.length < 2) stopShow()
    // the screen stays on during a slideshow and while a video plays
    IdleInhibitor { window: win; enabled: win.showing && !win.showPaused || win.stage && win.stage.showsVideo && win.stage.playing }

    // ── video thumbnails for the swatches and the backdrop (cache shared with the wallpaper tray) ──
    readonly property string thumbDir: cacheDir + "/valorant-ui/wall-thumbs"
    property var thumbsMade: ({})   // made or remade while open: their URL changes once, so only they load again
    property var thumbsQueue: []
    function thumbsFor(d) {
        if (!d || thumbsQueue.indexOf(d) >= 0) return;
        thumbsQueue = thumbsQueue.concat([d]);
        if (!thumbs.running) thumbs.next();
    }
    Process {
        id: thumbs
        function next() {
            if (!win.thumbsQueue.length) return;
            command = win.nakar("photo", "thumbnails", win.thumbsQueue[0]);
            win.thumbsQueue = win.thumbsQueue.slice(1);
            running = true;
        }
        onExited: Qt.callLater(next)
        stdout: SplitParser {
            onRead: p => { const m = Object.assign({}, win.thumbsMade); m[p] = true; win.thumbsMade = m; }
        }
    }
    function thumbFor(p) {
        return !p ? "" : Media.isVideo(p) ? Format.url(thumbDir + "/" + Qt.md5(p) + ".jpg") + (thumbsMade[p] ? "?1" : "") : src(p);
    }

    // the theme face. Borrows its viewer (`stage`) from the engine and can intercept keys (`key`)
    readonly property var look: face.item
    readonly property var stage: look ? look.stage : null
    readonly property var info: look ? look.info : null
    readonly property bool full: fullscreen
    function toggleFull() { fullscreen = !fullscreen; }

    readonly property bool isImage: !!cur && !cur.video
    readonly property string stageRes: stage ? stage.resText : ""
    function toggleInfo() { if (info) info.toggle(); }
    readonly property bool isShot: isImage && cur.shot
    property bool copied: false
    function say(t, bad) { toast.show(t, bad); }

    // ── actions ─────────────────────────────────────────────────────────────
    // a file that cannot be read is not equipped nor sent to Satty
    readonly property bool readable: !!cur && !!stage && !stage.failed
    function unreadable() { if (cur && !readable) say(qsTr("Can't open this file")); return !readable; }
    function setWallpaper() { if (unreadable()) return; Quickshell.execDetached(nakar("background", cur.path)); say(qsTr("WALLPAPER SET")); }
    function copy() { if (!isImage) return; Quickshell.execDetached(["sh", "-c", 'wl-copy < "$1"', "sh", cur.path]); copied = true; say(qsTr("COPIED TO CLIPBOARD")); }
    // crop and draw in Satty (nakar photo edit): Save overwrites the picture (the previous one goes to the trash),
    // Save as makes a copy. In its own session (setsid), so closing Gallery leaves Satty open
    function edit() {
        if (isImage && !unreadable()) editor.edit(cur.path);
    }
    PhotoEditor {
        id: editor
        app: win
        onFinished: (path, saved, text) => {
            if (saved) {
                win.reload(path);
                const i = win.items.findIndex(it => it.path === path);
                if (i >= 0) win.index = i; else win.want = path;
            }
            if (text) win.say(text);
        }
    }
    // GIRAR / VOLTEAR (nakar photo rotate): saved over the picture straight away, the one before into the bin. Keys
    // pressed while one is saving are kept and saved together right after
    function turn(op) {
        if (!isImage || unreadable() || editor.running) return;
        if (!Media.turnable(cur.path)) { say(qsTr("This image type can't be rotated")); return; }
        if (turner.busy) {
            if (cur.path === turner.path) turner.queue = turner.queue.concat([op]);
            return;
        }
        turner.start(cur.path, [op]);
    }
    Process {
        id: turner
        property string path
        property var ops: []
        property var queue: []
        // set at once (running only turns true once the process has started: a key pressed in
        // between started a second one and that turn was lost)
        property bool busy: false
        function start(p, list) {
            busy = true;
            path = p; ops = list; queue = [];
            command = win.nakar("photo", "rotate", p, ...list);
            running = true;
        }
        onExited: code => {
            const p = path, mirrored = ops.every(o => o === "h" || o === "v");
            if (code === 0 || code === 5) {
                win.reload(p);
                const i = win.items.findIndex(it => it.path === p);
                if (i >= 0) win.index = i;
                // the folder hears of it late (it may still miss the picture): it is the one asked for
                win.want = p;
            }
            if (code === 0) win.say(mirrored ? qsTr("Flipped · previous version moved to Trash") : qsTr("Rotated · previous version moved to Trash"));
            else if (code === 5) win.say(mirrored ? qsTr("Flipped · previous version kept as \"_ANTERIOR\"") : qsTr("Rotated · previous version kept as \"_ANTERIOR\""));
            else if (code === 4) win.say(qsTr("Can't save to this folder"));
            else if (code === 6) win.say(qsTr("This image type can't be rotated"));
            else win.say(qsTr("Couldn't rotate"));
            // the keys pressed meanwhile (and any pressed before it starts: busy stays up)
            if (queue.length && (code === 0 || code === 5)) Qt.callLater(() => turner.start(p, turner.queue));
            else { busy = false; win.syncList(); }
        }
    }
    // a picture saved over: its URL changes once more, so the stage, the swatch and the backdrop read it again
    property var edits: ({})
    function reload(p) { const m = Object.assign({}, edits); m[p] = (m[p] || 0) + 1; edits = m; }
    function src(p) { return Format.url(p) + (edits[p] ? "?e" + edits[p] : ""); }
    function reveal() { if (cur) Quickshell.execDetached(nakar("show", cur.path)); }
    // send to trash; Ctrl+Z restores it (from this window, newest to oldest)
    signal trashed(var paths)
    signal recovered(var paths)
    function trash() { if (cur && !bin.busy) { win.stage.stop(); bin.trash([cur.path]); } }
    function trashAll(paths) { bin.trash(paths); }
    function undoTrash() { bin.undo(); }
    Trash {
        id: bin
        win: win
        onTrashed: paths => { win.forget(paths); win.trashed(paths); }
        onRecovered: paths => { win.recovered(paths); if (!win.home) win.openAgain(paths[0]); }
        onSaid: (text, bad) => win.say(text, bad)
    }
    // a file just restored to the folder: show it once the folder sees it
    function openAgain(p) { if (pool) want = p; else if (Format.dirName(p) === dir) { want = p; syncList(); } else openFile(p); }

    // rename (F2): extension stays untouched
    function rename() { if (cur) namer.open(cur.path); }
    function renamed(from, to) {
        const i = prefs.favs.indexOf(from);
        if (i >= 0) { const f = prefs.favs.slice(); f[i] = to; prefs.favs = f; }
        prefs.albums = prefs.albums.map(a => Object.assign({}, a, {items: a.items.map(p => p === from ? to : p)}));
        want = to;
        if (pool) { pool = pool.map(it => it.path === from ? Object.assign({}, it, {path: to, name: Format.baseName(to)}) : it); syncList(); }
        say(qsTr("RENAMED"));
    }

    function refocus() { keys.forceActiveFocus(); }
    // ── keys ────────────────────────────────────────────────────────────────
    Item {
        id: keys
        anchors.fill: parent
        focus: true
        Component.onCompleted: forceActiveFocus()
        Keys.onPressed: ev => {
            const k = ev.key, ctrl = ev.modifiers & Qt.ControlModifier;
            if (ctrl && k === Qt.Key_Q) { Qt.quit(); return; }
            if (win.look.key(k, ev.modifiers)) { ev.accepted = true; return; }
            if (win.home) {
                if (k !== Qt.Key_Escape && k !== Qt.Key_Q) return;
                Qt.quit();
                ev.accepted = true;
                return;
            }
            if (win.showing) {
                if (k === Qt.Key_Escape || k === Qt.Key_Q || k === Qt.Key_P) win.stopShow();
                else if (k === Qt.Key_Space) win.pauseShow();
                else if (k === Qt.Key_Right || k === Qt.Key_PageDown) win.showStep(1);
                else if (k === Qt.Key_Left || k === Qt.Key_PageUp) win.showStep(-1);
                else if (k === Qt.Key_Up) win.showSpeed(-1);
                else if (k === Qt.Key_Down) win.showSpeed(1);
                else if (k === Qt.Key_M) win.stage.toggleMute();
                else return;
                ev.accepted = true;
                return;
            }
            if (k === Qt.Key_Escape && win.info.open) win.info.open = false;
            else if (k === Qt.Key_Escape && win.full) win.toggleFull();
            else if ((k === Qt.Key_Escape || k === Qt.Key_Backspace) && win.fromHome) win.goHome();
            else if (k === Qt.Key_Escape || k === Qt.Key_Q) Qt.quit();
            else if (k === Qt.Key_F || k === Qt.Key_F11) win.toggleFull();
            else if (k === Qt.Key_Right || k === Qt.Key_PageDown) win.go(1);
            else if (k === Qt.Key_Left || k === Qt.Key_PageUp) win.go(-1);
            else if (k === Qt.Key_Home) win.index = 0;
            else if (k === Qt.Key_End) win.index = Math.max(0, win.items.length - 1);
            else if (k === Qt.Key_Space) win.stage.togglePlay();
            else if (k === Qt.Key_M) win.stage.toggleMute();
            else if (k === Qt.Key_Plus || k === Qt.Key_Equal) win.stage.zoomBy(1.25);
            else if (k === Qt.Key_Minus) win.stage.zoomBy(0.8);
            else if (k === Qt.Key_0) win.stage.fit();
            else if (k === Qt.Key_1) win.stage.current();
            else if (ctrl && k === Qt.Key_C) win.copy();
            else if (k === Qt.Key_E && !ctrl) win.edit();
            else if (k === Qt.Key_W && !ctrl) win.setWallpaper();
            else if (k === Qt.Key_F2) win.rename();
            else if (ctrl && k === Qt.Key_Z) win.undoTrash();
            else if (k === Qt.Key_R && !ctrl) win.turn(ev.modifiers & Qt.ShiftModifier ? "l" : "r");
            else if (k === Qt.Key_H && !ctrl) win.turn("h");
            else if (k === Qt.Key_V && !ctrl) win.turn("v");
            else if (k === Qt.Key_P && !ctrl) win.startShow();
            else if (k === Qt.Key_I && !ctrl) win.toggleInfo();
            else if (k === Qt.Key_O && !ctrl) win.cycleOrder();
            else if (k === Qt.Key_D && !ctrl) ev.modifiers & Qt.ShiftModifier ? win.toggleOnlyFavs() : win.toggleFav();
            else if (k === Qt.Key_Delete) win.trash();
            else return;
            ev.accepted = true;
        }
    }

    // ── face: provided by the theme ───────────────────────────────────────
    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", {win: win})
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", {win: win})
    }
    RenameBox { id: namer; onRenamed: (from, to) => win.renamed(from, to); onClosed: win.refocus() }
    Toast { id: toast; anchors.horizontalCenter: parent.horizontalCenter; y: win.look ? win.look.toastY : 52 }
}
