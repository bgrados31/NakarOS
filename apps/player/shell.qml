//@ pragma AppId org.nakar.player
import QtQuick
import Nakar.Parts
import QtQuick.Dialogs
import QtMultimedia
import Qt.labs.folderlistmodel
import Quickshell
import Quickshell.Io
import "tactical" as Tactical     // Quickshell only knows folders imported here; the face is loaded on demand
import "nacre" as Nacre

// Player: sound files. It plays the one that is opened and goes on with the others in its folder. Without a file, the cover page
// (Home); going back to it doesn't stop the music. A single window: opening another file brings it here (`single`).
// This file is the engine: what plays, the queue, the keys. What you see is the face of the theme (tactical/ or nacre/).
// Keys: Space pause · ← → 5 s · PgUp / PgDn another file · ↑ ↓ volume · M mute · R repeat · S shuffle ·
// ] [ = speed · E tags · Ctrl+F search the folder · Ctrl+O open · Esc go back or close.
AppWindow {
    id: win
    title: home || !cur ? qsTr("Player · Home") : qsTr("Player · %1").arg(cur.name)
    implicitWidth: 1100
    implicitHeight: 640
    readonly property string coverDir: cacheDir + "/nakar/artworks"
    property string want: ""        // the file to play once its folder is read
    property string dir: ""
    readonly property var look: face.item
    readonly property bool library: !!look && !!look.library      // the face has a library: you can always go back to it
    // no file given (the launcher): the front page; a file opened from there gets the back arrow
    property bool home: true
    property bool fromHome: false
    Component.onCompleted: { const f = Quickshell.env("NAKAR_FILE") || ""; if (f) { openFile(f); fromHome = false; } }
    function openFile(p) {
        if (!p) return;
        fromHome = fromHome || home;
        home = false;
        skips = -1;
        pool = null; listId = ""; listName = "";
        want = p;
        const d = p.substring(0, p.lastIndexOf("/"));
        if (d === dir && folder.status === FolderListModel.Ready) syncList(); else dir = d;
    }
    // `nakar app player FILE` with the window already open
    IpcHandler {
        target: "player"
        function open(p: string): void { if (p) win.openFile(p); }
        function toggle(): void { win.toggle(); }
        function home(): void { win.home = true; }
    }

    // what QtMultimedia (FFmpeg) plays; MIDI is not among them
    readonly property var audioExt: ["mp3", "flac", "ogg", "oga", "opus", "wav", "m4a", "aac", "wma", "aiff", "aif", "ape", "wv", "mka", "weba"]
    FolderListModel {
        id: folder
        folder: Format.url(win.dir || "/nonexistent")
        showDirs: false
        showHidden: false
        sortField: FolderListModel.Name
        caseSensitive: false
        nameFilters: win.audioExt.map(e => "*." + e)
        onStatusChanged: if (status === FolderListModel.Ready) win.syncList()
        onCountChanged: if (status === FolderListModel.Ready) win.syncList()
    }
    property var items: []          // { path, name, size }
    property int index: -1
    readonly property var cur: index >= 0 && index < items.length ? items[index] : null
    // a file opened that the folder filter leaves out (no extension, .mid…): kept at the top of the
    // list so it is still tried, and the player says if it cannot read it
    property string extra: ""
    // while the tag editor swaps a file (the old one to the trash, then the new one in its place) the folder
    // may be read when the file is missing: those reads are skipped, or the player would move on to another
    // file. swapPath is set from the save until 5 s after it ends.
    property string swapPath: ""
    Timer { id: swapTimer; interval: 5000; onTriggered: { win.swapPath = ""; win.syncList(); } }
    // ── queue: tracks added from the library. Without it, the folder plays ──
    property var pool: null         // tracks in order
    property string listId: ""      // which album, artist, or playlist it came from
    property string listName: ""
    function playList(list, i, id, name, mixed) {
        if (!list.length) return;
        if (mixed !== undefined && mixed !== shuffle) { saved.shuffle = mixed; saveVol.restart(); }
        const at = i >= 0 ? i : shuffle ? Math.floor(Math.random() * list.length) : 0;
        listId = id || ""; listName = name || "";
        want = ""; extra = ""; skips = -1;
        setPool(list, list[at].path);
        if (shuffle) reshuffle();
        restart();
    }
    // updates the queue without touching what is playing
    function setPool(list, keep) {
        const i = list.findIndex(it => it.path === (keep || curPath));
        syncing = true;
        pool = list; items = list; index = i >= 0 ? i : Math.min(Math.max(0, index), list.length - 1);
        syncing = false;
        if (shuffle) mendOrder();
        load();
    }
    // what comes next, in the order it will play
    readonly property var upNext: {
        if (!cur) return [];
        if (!shuffle) return items.slice(index + 1);
        const by = {}; for (const it of items) by[it.path] = it;
        return order.slice(order.indexOf(curPath) + 1).map(p => by[p]).filter(it => it);
    }
    function setNext(list) {        // sets `list` as what comes next
        const now = cur, keep = shuffle ? order.slice(0, order.indexOf(curPath) + 1) : items.slice(0, index + 1).map(it => it.path);
        const later = {}; for (const it of list) later[it.path] = true;
        const before = keep.filter(p => p === curPath || !later[p]);
        const by = {}; for (const it of items.concat(list)) by[it.path] = it;
        if (shuffle) order = before.concat(list.map(it => it.path));
        setPool(before.map(p => by[p]).concat(list), now.path);
    }
    function fresh(list) { const seen = {}; return list.filter(it => { const bad = seen[it.path] || it.path === curPath; seen[it.path] = true; return !bad; }); }
    function queueNext(list) { if (!cur) return playList(list, 0); const l = fresh(list), has = {}; for (const it of l) has[it.path] = true; setNext(l.concat(upNext.filter(it => !has[it.path]))); }
    function queueLast(list) { if (!cur) return playList(list, 0); const l = fresh(list), has = {}; for (const it of l) has[it.path] = true; setNext(upNext.filter(it => !has[it.path]).concat(l)); }
    function queueMove(from, to) { const l = upNext.slice(); l.splice(to, 0, l.splice(from, 1)[0]); setNext(l); }
    function queueDrop(i) { const l = upNext.slice(); l.splice(i, 1); setNext(l); }
    function playNow(path) { const i = items.findIndex(it => it.path === path); if (i >= 0) { skips = -1; index = i; restart(); } }
    // removed or reordered
    function forget(paths) {
        if (!pool) return;
        const l = pool.filter(it => paths.indexOf(it.path) < 0);
        if (l.length !== pool.length) { const was = playing, gone = paths.indexOf(curPath) >= 0; if (!l.length) player.stop(); setPool(l); if (gone && was && l.length) restart(); }
    }

    function syncList() {
        if (pool || !dir) return;   // an empty folder URL reads the working directory
        const out = [];
        for (let i = 0; i < folder.count; i++)
            out.push({ path: folder.get(i, "filePath"), name: folder.get(i, "fileName"), size: folder.get(i, "fileSize") });
        const keep = want || (cur ? cur.path : "");
        if (swapPath && keep === swapPath && !out.some(it => it.path === keep)) return;   // between its two versions
        const asked = want !== "";
        want = "";
        if (asked) extra = keep;
        // the folder is read in batches: the file turns up in a later one
        if (extra && (extra.substring(0, extra.lastIndexOf("/")) !== dir || out.some(it => it.path === extra))) extra = "";
        if (extra) out.unshift({ path: extra, name: extra.substring(extra.lastIndexOf("/") + 1), size: -1 });
        const was = index;
        const i = out.findIndex(it => it.path === keep);
        // items and index change together: in between, cur pointed at another file and that stopped the player
        syncing = true;
        items = out;
        // the playing file was deleted or renamed: stop on the one that took its place
        index = i >= 0 ? i : out.length ? Math.max(0, Math.min(was, out.length - 1)) : -1;
        syncing = false;
        if (shuffle) { if (asked) reshuffle(); else mendOrder(); }
        load();
        if (asked) restart();
    }
    // the player's file changes only when the shown file really does (not on every re-read of the folder)
    property bool syncing: false
    property string loaded: ""
    readonly property string curPath: cur ? cur.path : ""
    onCurPathChanged: if (!syncing) load()
    function load() {
        if (curPath === loaded) return;
        notePlace();                // what was playing before releasing it: afterwards the position no longer belongs to it
        swapping = true; player.stop(); swapping = false;
        loaded = curPath;
        failed = "";
        tagTitle = ""; tagArtist = ""; tagAlbum = "";
        // long items (a podcast, an audiobook) resume where they were left off
        if (resumeAt < 0 && places[curPath] > 0) { player.source = ""; resumeAt = places[curPath]; resumePlay = false; }    // clearing it fires "loaded": before resumeAt
        player.source = Format.url(curPath);
        noteLast();
    }
    function go(d) {
        if (!items.length) return;
        if (shuffle) {
            let at = order.indexOf(curPath);
            if (at < 0) { reshuffle(); at = 0; }
            const p = order[(at + d + order.length) % order.length];
            index = items.findIndex(it => it.path === p);
        } else index = (index + d + items.length) % items.length;
        restart();
    }
    function pick(i) { skips = -1; index = i; if (shuffle) reshuffle(); restart(); }

    // shuffle (S, the crossed arrows): the folder in a random order with the playing file first; next and previous walk
    // that order (previous goes back to the one heard before); picking a file shuffles again from it. Remembered.
    readonly property bool shuffle: saved.shuffle
    property var order: []          // the paths, in the order they play while shuffling
    function setShuffle(on) { saved.shuffle = on; volFile.writeAdapter(); if (on) reshuffle(); }
    function mix(a) {
        for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); const t = a[i]; a[i] = a[j]; a[j] = t; }
        return a;
    }
    function reshuffle() {
        const rest = mix(items.map(it => it.path).filter(p => p !== curPath));
        order = curPath ? [curPath].concat(rest) : rest;
    }
    // the folder was read again: the order stays; files gone leave it, new ones go in at random after the current one
    function mendOrder() {
        const paths = items.map(it => it.path);
        const kept = order.filter(p => paths.indexOf(p) >= 0);
        if (kept.indexOf(curPath) < 0) return reshuffle();
        const at = kept.indexOf(curPath);
        for (const p of paths) if (kept.indexOf(p) < 0) kept.splice(at + 1 + Math.floor(Math.random() * (kept.length - at)), 0, p);
        order = kept;
    }
    readonly property bool atLast: shuffle ? order.length > 0 && order.indexOf(curPath) === order.length - 1 : index >= items.length - 1

    // ── playback ────────────────────────────────────────────────────────────
    // repeat: 0 = the folder once, 1 = the folder over and over, 2 = this file
    property int repeat: 0
    property string failed: ""      // the file the player could not read
    readonly property bool playing: player.playbackState === MediaPlayer.PlayingState
    function restart() {
        failed = "";
        if (resumeAt >= 0) resumePlay = true;       // wait until it is in place
        else { player.stop(); player.position = 0; if (cur) player.play(); }
    }
    function toggle() {
        if (!cur || failed === cur.path) return;
        if (playing) player.pause(); else player.play();
    }
    function seekBy(ms) { if (player.seekable) player.position = Math.max(0, Math.min(player.duration, player.position + ms)); }
    // the speed (0,75× to 2×, the tone kept), remembered with the volume
    readonly property var speeds: [0.75, 1, 1.25, 1.5, 1.75, 2]
    readonly property real speed: speeds.indexOf(saved.speed) >= 0 ? saved.speed : 1
    function speedText(r) { return String(r).replace(".", Qt.locale().decimalPoint) + "×"; }
    function setSpeed(r) { saved.speed = r; volFile.writeAdapter(); }
    // d: +1 faster, -1 slower; wrap: past 2× back to 0,75× (a click), else it stops at the ends (the wheel, keys)
    function stepSpeed(d, wrap) {
        const i = speeds.indexOf(speed) + d;
        setSpeed(wrap ? speeds[(i + speeds.length) % speeds.length] : speeds[Math.max(0, Math.min(speeds.length - 1, i))]);
    }
    function setVolume(v) { saved.volume = Math.max(0, Math.min(1, v)); out.muted = false; saveVol.restart(); }
    // the volume is remembered between files and windows (~/.local/state/nakar/player.json)
    FileView {
        id: volFile
        path: win.stateDir + "/nakar/player.json"
        printErrors: false
        JsonAdapter { id: saved; property real volume: 0.8; property real speed: 1; property bool shuffle: false; property var recent: []
            property var favs: []; property var plays: ({}); property var places: ({}); property var last: null; property string sort: "title" }
    }
    Timer { id: saveVol; interval: 500; onTriggered: volFile.writeAdapter() }
    property string heard: ""
    readonly property alias prefs: saved
    readonly property real volume: saved.volume
    function savePrefs() { saveVol.restart(); }
    // favorites and play count for each track
    readonly property var favs: saved.favs
    readonly property var plays: saved.plays
    function isFav(p) { return favs.indexOf(p) >= 0; }
    function setFav(paths, on) { const rest = favs.filter(p => paths.indexOf(p) < 0); saved.favs = on ? paths.concat(rest) : rest; savePrefs(); }
    function toggleFav() { if (cur) { const on = !isFav(curPath); setFav([curPath], on); say(on ? qsTr("Added to favorites", "song") : qsTr("Removed from favorites", "feminine")); } }
    function say(t, bad) { note.show(t, bad); }
    // saved position for items longer than 20 minutes
    readonly property var places: saved.places
    function notePlace() {
        if (!loaded || player.duration < 1200000) return;
        const m = Object.assign({}, saved.places), at = Math.round(player.position);
        if (at > 60000 && at < player.duration - 60000) m[loaded] = at; else delete m[loaded];
        saved.places = m;
    }
    // last session: when reopening, the queue is still there, paused
    function noteLast() { if (pool && cur) { saved.last = {id: listId, name: listName, paths: pool.slice(0, 1000).map(it => it.path), at: index, pos: Math.round(player.position)}; savePrefs(); } }
    function restore(byPath) {
        const l = saved.last;
        if (cur || !l || !l.paths) return;
        const list = l.paths.map(p => byPath[p]).filter(it => it);
        if (!list.length) return;
        listId = l.id || ""; listName = l.name || "";
        resumeAt = byPath[l.paths[l.at]] ? l.pos || 0 : 0; resumePlay = false;
        setPool(list, l.paths[l.at]);
    }
    Timer { interval: 10000; repeat: true; running: win.playing; onTriggered: { win.notePlace(); win.noteLast(); } }
    property bool swapping: false
    onPlayingChanged: if (!playing && loaded && !swapping) { notePlace(); noteLast(); }

    // sleep timer: after a delay (fades out at the end) or when the track finishes
    property real sleepAt: 0
    property bool sleepAfter: false
    property real now: 0
    readonly property bool sleeping: sleepAt > 0 || sleepAfter
    readonly property string sleepText: sleepAfter ? qsTr("After this song") : sleepAt > 0 ? qsTr("%1 min").arg(Math.max(1, Math.ceil((sleepAt - now) / 60000))) : ""
    readonly property real dim: sleepAt > 0 ? Math.max(0, Math.min(1, (sleepAt - now) / 20000)) : 1
    function setSleep(min) { now = Date.now(); sleepAfter = min < 0; sleepAt = min > 0 ? now + min * 60000 : 0; }
    Timer { interval: win.sleepAt - win.now < 25000 ? 250 : 5000; repeat: true; running: win.sleepAt > 0; onTriggered: { win.now = Date.now(); if (win.now >= win.sleepAt) { player.pause(); win.setSleep(0); } } }

    // current position as shown by the clock and bar: 4 times a second while playing and immediately on seek
    // (the backend emits it 20 times a second, and each one repainted the whole window)
    property real pos: 0
    Timer { interval: 250; repeat: true; running: win.playing; onTriggered: win.pos = player.position; onRunningChanged: win.pos = player.position }
    Connections { target: player; function onPositionChanged() { if (!win.playing || Math.abs(player.position - win.pos) > 1000) win.pos = player.position; } }
    readonly property alias player: player
    readonly property alias out: out
    // while it moves on by itself, a file it cannot read is skipped (once round the folder at most);
    // one you pick yourself stays and says so
    property int skips: -1
    function ended() {
        if (loaded && saved.places[loaded]) notePlace();
        if (sleepAfter) { setSleep(0); return; }
        if (repeat === 2) { player.position = 0; player.play(); return; }
        if (atLast && repeat !== 1) { skips = -1; return; }   // the last one: stop on it
        if (skips < 0) skips = 0;
        if (atLast && shuffle) reshuffle();   // round again: a new order (the one that just ended is not next)
        go(1);
    }
    function unreadable() {
        if (cur) failed = cur.path;
        if (skips >= 0 && skips < items.length) { skips++; ended(); }
        else skips = -1;
    }
    MediaPlayer {
        id: player
        audioOutput: AudioOutput { id: out; volume: saved.volume * win.dim }
        playbackRate: win.speed
        pitchCompensation: true
        onErrorOccurred: (e, s) => win.unreadable()
        onPlaybackStateChanged: if (playbackState === MediaPlayer.PlayingState) {
            win.skips = -1;
            if (win.heard !== win.loaded) { win.heard = win.loaded; win.remember(win.loaded); }
            win.noteLast();
        }
        onMetaDataChanged: win.readTags()
        // the end of a file; and, after the tags were saved, back where it was
        onMediaStatusChanged: {
            if (mediaStatus === MediaPlayer.EndOfMedia) win.ended();
            else if (mediaStatus === MediaPlayer.LoadedMedia && win.resumeAt >= 0) {
                position = win.resumeAt; win.resumeAt = -1;
                if (win.resumePlay) play();
            }
        }
    }
    // the tags, else the file name; the artist line stays empty without them
    property string tagTitle: ""
    property string tagArtist: ""
    property string tagAlbum: ""
    function readTags() {
        const m = player.metaData;
        tagTitle = (m.stringValue(MediaMetaData.Title) || "").trim();
        tagArtist = (m.stringValue(MediaMetaData.ContributingArtist) || m.stringValue(MediaMetaData.AlbumArtist) || "").trim();
        tagAlbum = (m.stringValue(MediaMetaData.AlbumTitle) || "").trim();
    }
    readonly property string shownTitle: tagTitle || (cur ? cur.title || cur.name.replace(/\.\w+$/, "") : "")

    // the cover: embedded art (cached as jpg) or the folder's cover image
    readonly property string cover: coverFor.url
    CoverFor { id: coverFor; win: win; path: win.loaded }

    // what you listened to, newest first (the front page's FEATURED and RECIENTES), kept with the volume
    readonly property var recent: saved.recent
    function remember(p) {
        const n = Object.assign({}, saved.plays); n[p] = (n[p] || 0) + 1; saved.plays = n;
        saved.recent = [{ path: p, time: Date.now() }].concat(saved.recent.filter(r => r.path !== p)).slice(0, 200);
        saveVol.restart();
    }
    FileDialog {
        id: chooser
        title: qsTr("Open audio file")
        currentFolder: Format.url(win.dir || win.homeDir + "/Music")
        nameFilters: [qsTr("Audio (%1)").arg(win.audioExt.map(e => "*." + e).join(" ")), qsTr("All files (*)")]
        onAccepted: win.openFile(decodeURIComponent(selectedFile.toString().replace("file://", "")))
    }
    function chooseFile() { chooser.open(); }
    // "Edit tags" (E, the pencil): the editor; once saved, the file is read again where it was
    function editTags() { if (cur && failed !== cur.path) tagEd.open(cur.path); }
    function editTagsOf(p) { tagEd.open(p); }
    function refocus() { keyItem.forceActiveFocus(); }
    signal tagsWritten(string path)
    property real resumeAt: -1
    property bool resumePlay: false
    function tagsSaved(p, msg) {
        swapTimer.restart();
        say(msg);
        tagsWritten(p);
        if (p !== loaded) return;
        const at = player.position, was = playing;
        coverWipe.command = ["rm", "-f", coverDir + "/" + Qt.md5(p) + ".jpg"];
        coverWipe.running = true;
        player.stop();          // (says "loaded" for the old file at once: the place is set after it)
        player.source = "";
        resumeAt = at; resumePlay = was;
        player.source = Format.url(p);
    }
    Process { id: coverWipe; onExited: coverFor.look() }
    signal trashed(var paths)
    signal recovered(var paths)
    function trash(paths) { bin.trash(paths); }
    function undoTrash() { bin.undo(); }
    Trash {
        id: bin
        win: win
        onTrashed: paths => { win.forget(paths); win.trashed(paths); }
        onRecovered: paths => win.recovered(paths)
        onSaid: (text, bad) => win.say(text, bad)
    }
    function reveal() { if (cur) Quickshell.execDetached(nakar("show", cur.path)); }

    // ── keys ────────────────────────────────────────────────────────────────
    // every key of the window (the QA calls it too); true when it was used
    function handleKey(k, mods) {
        if (tagEd.shown) { if (k === Qt.Key_Escape) tagEd.close(); return true; }   // the editor keeps the keyboard input
        if (win.look && win.look.key(k, mods)) return true;
        if (win.home && !win.library) {
            if (k === Qt.Key_Escape || k === Qt.Key_Q) Qt.quit();
            else if (k === Qt.Key_O && (mods & Qt.ControlModifier)) win.chooseFile();
            else if (k === Qt.Key_Space && win.cur) win.toggle();
            else return false;
            return true;
        }
        if ((k === Qt.Key_Escape || k === Qt.Key_Backspace) && !win.home && (win.fromHome || win.library)) win.home = true;
        else if (k === Qt.Key_Escape || k === Qt.Key_Q) Qt.quit();
        else if (k === Qt.Key_O && (mods & Qt.ControlModifier)) win.chooseFile();
        else if (k === Qt.Key_Space || k === Qt.Key_K || k === Qt.Key_MediaPlay || k === Qt.Key_MediaTogglePlayPause) win.toggle();
        else if (k === Qt.Key_Right || k === Qt.Key_L) win.seekBy(5000);
        else if (k === Qt.Key_Left || k === Qt.Key_J) win.seekBy(-5000);
        else if (k === Qt.Key_PageDown || k === Qt.Key_N || k === Qt.Key_MediaNext) win.go(1);
        else if (k === Qt.Key_PageUp || k === Qt.Key_P || k === Qt.Key_MediaPrevious) win.go(-1);
        else if (k === Qt.Key_Up) win.setVolume(saved.volume + 0.05);
        else if (k === Qt.Key_Down) win.setVolume(saved.volume - 0.05);
        else if (k === Qt.Key_M) out.muted = !out.muted;
        else if (k === Qt.Key_R) win.repeat = (win.repeat + 1) % 3;
        else if (k === Qt.Key_S) win.setShuffle(!win.shuffle);
        else if (k === Qt.Key_D) win.toggleFav();
        else if (k === Qt.Key_Home) player.position = 0;
        else if (k === Qt.Key_BracketRight) win.stepSpeed(1, false);
        else if (k === Qt.Key_BracketLeft) win.stepSpeed(-1, false);
        else if (k === Qt.Key_Equal) win.setSpeed(1);
        else if (k === Qt.Key_E) win.editTags();
        else return false;
        return true;
    }
    Item {
        anchors.fill: parent
        id: keyItem
        focus: true
        Component.onCompleted: forceActiveFocus()
        Keys.onPressed: ev => { ev.accepted = win.handleKey(ev.key, ev.modifiers); }
    }

    function comeUp() { Quickshell.execDetached(nakar("app", "player")); }     // if the window is already open, bring it to the front
    Remote { win: win }
    TagEditor { id: tagEd; win: win; onClosed: win.refocus() }
    Toast { id: note; anchors.horizontalCenter: parent.horizontalCenter; y: win.look && win.look.toastY !== undefined ? win.look.toastY : parent.height - height - 22 }
    // ── face: provided by the theme ───────────────────────────────────────
    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", {win: win})
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", {win: win})
    }
}
