import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

// Gallery face in NakarOS: a library of all photos and videos grouped by date, with the viewer on top.
// Sections: Photos, Albums, Favorites, and Videos. Keys: Ctrl+1...4 section · Ctrl+F search · + - size · arrows and Space select ·
// Ctrl+A all · Del to trash · E edit. Viewer keeps the usual shortcuts.
Item {
    id: face
    required property var win
    readonly property alias stage: view.stage
    readonly property alias info: info
    readonly property alias lib: library
    readonly property alias grid: grid
    readonly property alias editor: ed
    readonly property alias menu: menu
    readonly property alias ask: ask
    readonly property bool noteUp: note.shown
    readonly property real toastY: 72
    property string tab: "photos"
    property string open: ""             // open album
    readonly property var album: open ? library.album(open) : null
    readonly property string query: find.text.trim()
    readonly property var memory: remembered
    property var remembered: null        // recuerdo abierto
    readonly property bool narrow: width < 640

    function center() { if (win.pool === null || view.visible) Qt.callLater(view.center); }
    function wakeNote() { noteRest.restart(); }

    readonly property var shown: query ? library.search(query) : remembered ? library.some(remembered.items.map(it => it.path)) : album ? album.items
        : tab === "favorites" ? library.favs : tab === "videos" ? library.videos : library.items
    readonly property bool gridUp: query !== "" || !!remembered || !!album || tab !== "albums"
    onOpenChanged: grid.clearPick()
    onTabChanged: { grid.clearPick(); grid.toTop(); }
    onAlbumChanged: if (open && !album && library.ready) open = ""
    function go(id) { find.text = ""; remembered = null; open = ""; tab = id; }
    function back() { if (win.home) { if (query) find.text = ""; else if (remembered) remembered = null; else open = ""; win.refocus(); } else win.goHome(); }
    function chosen() { return library.some(Object.keys(grid.picked)); }
    function newAlbum(paths) { ask.ask(qsTr("New album"), "", name => { const id = library.newAlbum(name, paths); grid.clearPick(); if (!paths.length) { face.go("albums"); face.open = id; } else win.say(qsTr("Album \"%1\" created").arg(name)); }, qsTr("CREATE"), false, true); }
    function albumMenu(from, paths) {
        menu.act = act => {
            if (act === "new") face.newAlbum(paths);
            else { library.addTo(act.slice(4), paths); grid.clearPick(); win.say(qsTr("Added to \"%1\"").arg(act.slice(4))); }
        };
        menu.openFrom(from, [{label: qsTr("New album…"), act: "new", icon: "plus"}].concat(library.albums.length ? [{sep: true}] : [], library.albums.map(a => ({label: a.name, act: "add:" + a.name, icon: "albums"}))));
    }
    function copyFiles(paths) { win.copyPaths(paths); win.say(paths.length > 1 ? qsTr("%1 files copied").arg(paths.length) : qsTr("File copied")); }
    function photoMenu(it, x, y) {
        const paths = grid.picked[it.path] ? Object.keys(grid.picked) : [it.path], many = paths.length > 1, fav = paths.every(p => win.isFav(p));
        menu.act = act => {
            if (act === "open") win.openIn(face.shown, it.path);
            else if (act === "fav") win.setFav(paths, !fav);
            else if (act === "copy") face.copyFiles(paths);
            else if (act === "wall") { Quickshell.execDetached(win.nakar("background", it.path)); win.say(qsTr("Wallpaper set", "feminine")); }
            else if (act === "show") Quickshell.execDetached(win.nakar("show", it.path));
            else if (act === "new") face.newAlbum(paths);
            else if (act === "out") library.takeFrom(face.album.name, paths);
            else if (act === "trash") win.trashAll(paths);
            else if (act.startsWith("add:")) { library.addTo(act.slice(4), paths); win.say(qsTr("Added to \"%1\"").arg(act.slice(4))); }
        };
        const list = [];
        if (!many) list.push({label: qsTr("Open"), act: "open", icon: "image"});
        list.push({label: fav ? qsTr("Remove from favorites") : qsTr("Favorite"), act: "fav", icon: fav ? "heartFill" : "heart"}, {label: many ? qsTr("Copy %1").arg(paths.length) : qsTr("Copy"), act: "copy", icon: "copy"});
        if (!many) list.push({label: qsTr("Set as wallpaper"), act: "wall", icon: "desktop"}, {label: qsTr("Show in folder"), act: "show", icon: "folder"});
        list.push({sep: true}, {label: qsTr("Add to new album…"), act: "new", icon: "plus"});
        for (const a of library.albums.slice(0, 6)) if (!face.album || a.id !== face.album.id) list.push({label: qsTr("Add to \"%1\"").arg(a.name), act: "add:" + a.name, icon: "albums"});
        if (face.album && face.album.own) list.push({label: qsTr("Remove from album"), act: "out", icon: "minus"});
        list.push({sep: true}, {label: qsTr("Move to Trash"), act: "trash", icon: "trash", danger: true, key: qsTr("Del")});
        menu.openAt(x, y, list);
    }
    function sizeMenu(from) {
        menu.act = act => face.win.prefs.zoom = Number(act);
        menu.openFrom(from, [qsTr("Years"), qsTr("Small", "photos"), qsTr("Medium", "photos"), qsTr("Large", "plural"), qsTr("Extra large")].map((t, i) => ({label: t, act: String(i), on: grid.zoom === i})), true);
    }
    function viewerMenu(from) {
        menu.act = act => ({copy: win.copy, wall: win.setWallpaper, draw: win.edit, rename: win.rename, show: win.reveal, slides: win.startShow, full: win.toggleFull, trash: win.trash,
            turn: () => win.turn("r"), album: () => face.newAlbum([win.cur.path])})[act]();
        const img = win.isImage;
        menu.openFrom(from, [img && {label: qsTr("Copy image"), act: "copy", icon: "copy", key: "Ctrl+C"}, {label: qsTr("Set as wallpaper"), act: "wall", icon: "desktop", key: "W"},
            img && {label: qsTr("Draw on image"), act: "draw", icon: "pencil"}, img && {label: qsTr("Rotate"), act: "turn", icon: "turn", key: "R"}, {label: qsTr("Rename"), act: "rename", icon: "rename", key: "F2"},
            {label: qsTr("Add to new album…"), act: "album", icon: "albums"}, {label: qsTr("Show in folder"), act: "show", icon: "folder"}, {sep: true},
            {label: qsTr("Slideshow"), act: "slides", icon: "play", key: "P"}, {label: qsTr("Fullscreen"), act: "full", icon: "full", key: "F"}, {sep: true},
            {label: qsTr("Move to Trash"), act: "trash", icon: "trash", danger: true, key: qsTr("Del")}].filter(e => e), true);
    }

    // a video behaves like any player; to go to the next item, use PgDn or the side arrows
    function film(k) {
        if (!stage.showsVideo) return false;
        if (k === Qt.Key_Right) stage.seek(10000);
        else if (k === Qt.Key_Left) stage.seek(-10000);
        else if (k === Qt.Key_Up) stage.louder(0.05);
        else if (k === Qt.Key_Down) stage.louder(-0.05);
        else if (k === Qt.Key_S && stage.subs.options.length > 1) { const all = stage.subs.options.map(o => o.id); stage.subs.choose(all[(all.indexOf(stage.subs.chosen) + 1) % all.length]); }
        else return false;
        return true;
    }
    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier;
        if (menu.visible) {
            if (k === Qt.Key_Escape) menu.close(); else if (k === Qt.Key_Down) menu.step(1); else if (k === Qt.Key_Up) menu.step(-1); else if (k === Qt.Key_Return || k === Qt.Key_Enter) menu.activate();
            return true;
        }
        if (ed.open) return ed.key(k, mods);
        if (!win.home) { if (k === Qt.Key_E && !ctrl && win.isImage && win.readable) { ed.start(win.cur.path); return true; } return !win.showing && !ctrl && film(k); }
        const tabs = ["photos", "albums", "favorites", "videos"];
        if (ctrl && k >= Qt.Key_1 && k <= Qt.Key_4) go(tabs[k - Qt.Key_1]);
        else if (ctrl && k === Qt.Key_F) find.start();
        else if (ctrl && k === Qt.Key_Z) win.undoTrash();
        else if (k === Qt.Key_Delete && grid.pickedCount) win.trashAll(Object.keys(grid.picked));
        else if (k === Qt.Key_Delete && gridUp && grid.cursor >= 0) win.trashAll([shown[grid.cursor].path]);
        else if (ctrl && k === Qt.Key_C && grid.pickedCount) copyFiles(Object.keys(grid.picked));
        else if (k === Qt.Key_D && !ctrl && (grid.pickedCount || grid.cursor >= 0)) { const p = grid.pickedCount ? Object.keys(grid.picked) : [shown[grid.cursor].path]; win.setFav(p, !p.every(x => win.isFav(x))); }
        else if (gridUp && grid.key(k, mods)) return true;
        else if ((k === Qt.Key_Escape || k === Qt.Key_Backspace) && (query || remembered || open)) back();
        else return k === Qt.Key_Escape || k === Qt.Key_Backspace || k === Qt.Key_Q;     // do not close accidentally inside the library
        return true;
    }

    Library { id: library; win: face.win }
    // a photo opened from the library tracks its changes
    Connections { target: library; function onItemsChanged() { if (face.win.pool && !face.win.home) { face.win.pool = face.shown; face.win.syncList(); } } }

    Shell {
        id: shell
        PhotoGrid {
            id: grid
            anchors.fill: parent
            visible: face.win.home && face.gridUp
            lib: library; win: face.win
            items: face.shown
            header: face.tab === "photos" && !face.open && !face.query && !face.remembered && library.memories.length ? memories : null
            bottomInset: pickedCount || face.narrow ? 60 + 2 * Theme.rim : Theme.rim
            onOpened: it => face.win.openIn(face.shown, it.path)
            onMenuAsked: (it, x, y) => face.photoMenu(it, x, y)
            Component { id: memories; Memories { lib: library; onOpened: m => { face.remembered = m; grid.toTop(); } } }
        }
        Albums {
            anchors.fill: parent
            visible: face.win.home && !face.gridUp
            lib: library
            onOpened: id => { face.open = id; grid.toTop(); }
            onCreate: face.newAlbum([])
            onMenuAsked: (a, x, y) => {
                if (!a.own) return;
                menu.act = act => act === "name" ? ask.ask(qsTr("Rename"), a.name, n => library.renameAlbum(a.name, n), qsTr("CHANGE"), false, true)
                    : ask.confirm(qsTr("Remove album"), qsTr("Photos won't be deleted; they stay in their folder."), () => library.dropAlbum(a.name), qsTr("REMOVE"));
                menu.openAt(x, y, [{label: qsTr("Rename"), act: "name", icon: "rename"}, {label: qsTr("Remove album"), act: "drop", icon: "trash", danger: true}]);
            }
        }
        Blank {
            visible: face.win.home && face.gridUp && library.ready && face.shown.length === 0
            icon: face.query ? "search" : face.tab === "favorites" ? "heart" : face.tab === "videos" ? "video" : "photos"
            title: face.query ? qsTr("Nothing matches \"%1\"").arg(face.query) : face.album ? qsTr("This album is empty") : face.tab === "favorites" ? qsTr("No favorites yet", "photos") : face.tab === "videos" ? qsTr("No videos") : qsTr("No photos yet")
            text: face.query ? qsTr("Try a month, year, folder or camera.") : face.album ? qsTr("Select photos in your library and add them from the bar below.") : face.tab === "favorites" ? qsTr("Click the heart on a photo, or press D, and it'll appear here.")
                : qsTr("Anything you save in Pictures, Videos, Downloads, Documents or Desktop appears here automatically.")
        }
        Say { visible: face.win.home && !library.ready && !library.items.length; anchors.centerIn: parent; quiet: true; text: qsTr("Scanning your photos…") }
        Viewer { id: view; anchors.fill: parent; visible: !face.win.home; win: face.win; lib: library; quiet: ed.open }

        islands: [
            TopBar {
                id: bar
                win: face.win; behind: shell.behind
                visible: !face.win.full || (view.awake && !face.win.showing)
                back: !face.win.home ? (face.win.fromHome && !ed.open) : face.query !== "" || !!face.remembered || face.open !== ""
                icon: "photos"
                title: ed.open ? qsTr("Edit") : !face.win.home ? (face.win.cur ? library.dayName(library.when(face.win.cur)) : "") : face.query ? qsTr("Search") : face.remembered ? face.remembered.title : face.album ? face.album.name : qsTr("Gallery")
                detail: ed.open ? Format.baseName(ed.path) : !face.win.home ? (face.win.cur ? (face.win.items.length > 1 ? qsTr("%1  ·  %2 of %3").arg(Qt.formatDateTime(new Date(library.when(face.win.cur)), "HH:mm")).arg(face.win.index + 1).arg(face.win.items.length) : Qt.formatDateTime(new Date(library.when(face.win.cur)), "HH:mm")) : "")
                    : face.gridUp && face.shown.length ? (grid.here || Format.plural(face.shown.length, qsTr("item"), qsTr("items"))) : ""
                onBackClicked: face.back()
                Item {
                    visible: face.win.home && !face.narrow
                    width: visible ? secs.implicitWidth + 8 : 0; height: 44
                    Glass { anchors.fill: parent; behind: shell.behind }
                    Segments { id: secs; x: 4; y: 4; compact: bar.width < 1060; mini: bar.width < 860; options: face.sections; current: face.query || face.remembered ? "" : face.tab; onPicked: id => face.go(id) }
                }
                tools: [
                    SearchPill { id: find; visible: face.win.home; hint: qsTr("Search \"January\", \"beach\"…"); wide: Math.min(240, bar.width * 0.36); onDone: face.win.refocus(); onAccepted: face.win.refocus(); onTextChanged: grid.toTop() },
                    RoundButton { id: sizes; visible: face.win.home && face.gridUp && bar.width >= 420; icon: "grid"; tip: qsTr("Size  ·  + and −"); onClicked: face.sizeMenu(sizes) },
                    RoundButton { visible: ed.open; icon: "undo"; tip: qsTr("Undo  ·  Ctrl+Z"); enabled: ed.past.length > 0; onClicked: ed.undo() },
                    RoundButton { visible: ed.open; icon: "redo"; tip: qsTr("Redo  ·  Ctrl+Y"); enabled: ed.next.length > 0; onClicked: ed.redo() },
                    RoundButton { visible: ed.open; label: qsTr("Cancel"); onClicked: ed.askClose() },
                    RoundButton { readonly property bool on_: !!face.win.cur && face.win.isFav(face.win.cur.path); visible: view.visible && !ed.open; icon: on_ ? "heartFill" : "heart"; on: on_; tip: qsTr("Favorite  ·  D"); onClicked: face.win.toggleFav() },
                    RoundButton { visible: view.visible && !ed.open && face.win.isImage; icon: "sliders"; tip: qsTr("Edit  ·  E"); enabled: face.win.readable; onClicked: ed.start(face.win.cur.path) },
                    RoundButton { visible: view.visible && !ed.open; icon: "info"; on: info.open; tip: qsTr("Info  ·  I"); onClicked: info.toggle() },
                    RoundButton { id: more; visible: view.visible && !ed.open; icon: "more"; tip: qsTr("More"); onClicked: face.viewerMenu(more) }
                ]
            },
            // in a narrow window, sections drop down
            ActionBar {
                behind: shell.behind
                shown: face.narrow && face.height >= 420 && face.win.home && !grid.pickedCount
                Segments { height: parent.height; compact: true; options: face.sections; current: face.tab; onPicked: id => face.go(id) }
            },
            ActionBar {
                id: act
                behind: shell.behind
                shown: face.win.home && face.gridUp && grid.pickedCount > 0
                readonly property bool allFav: shown && Object.keys(grid.picked).every(p => face.win.isFav(p))
                RoundButton { icon: "close"; tip: qsTr("Clear selection  ·  Esc"); onClicked: grid.clearPick() }
                Say { anchors.verticalCenter: parent.verticalCenter; strong: 640; rightPadding: 12; text: Format.plural(grid.pickedCount, qsTr("selected", "feminine"), qsTr("selected", "feminine plural")) }
                RoundButton { icon: act.allFav ? "heartFill" : "heart"; label: face.narrow ? "" : qsTr("Favorite"); tip: face.narrow ? qsTr("Favorite") : ""; onClicked: face.win.setFav(Object.keys(grid.picked), !act.allFav) }
                RoundButton { id: toAlbum; icon: "albums"; label: face.narrow ? "" : qsTr("Album"); tip: face.narrow ? qsTr("Add to album") : ""; onClicked: face.albumMenu(toAlbum, Object.keys(grid.picked)) }
                RoundButton { icon: "copy"; label: face.narrow ? "" : qsTr("Copy"); tip: face.narrow ? qsTr("Copy") : ""; onClicked: face.copyFiles(Object.keys(grid.picked)) }
                RoundButton { visible: !!face.album && !!face.album.own; icon: "minus"; label: face.narrow ? "" : qsTr("Remove"); tip: qsTr("Remove from album"); onClicked: { const p = Object.keys(grid.picked); grid.clearPick(); library.takeFrom(face.album.name, p); } }
                RoundButton { icon: "trash"; danger: true; label: face.narrow ? "" : qsTr("Trash"); tip: face.narrow ? qsTr("Move to Trash") : ""; onClicked: face.win.trashAll(Object.keys(grid.picked)) }
            },
            InfoSheet { id: info; win: face.win; lib: library; behind: null; x: face.width - width - Theme.rim; y: Theme.under; maxH: face.height - y - 60 - 2 * Theme.rim; visible: opacity > 0 && view.visible && !ed.open; onRename: face.win.rename() },
            Editor {
                id: ed
                win: face.win; behind: null
                onClosed: face.win.refocus()
                onSaved: (p, copy) => { face.win.reload(p); face.win.want = p; if (!face.win.pool) face.win.syncList(); face.win.say(copy ? qsTr("Copy saved") : qsTr("Saved · previous version moved to Trash")); }
            },
            // slideshow: current progress and controls; shown briefly and when paused
            ActionBar {
                id: note
                shown: face.win.showing && (face.win.showPaused || noteRest.running)
                rise: 28
                Timer { id: noteRest; interval: 2600 }
                RoundButton { icon: face.win.showPaused ? "play" : "pause"; tip: qsTr("Space"); onClicked: face.win.pauseShow() }
                Say { anchors.verticalCenter: parent.verticalCenter; strong: 620; rightPadding: 10; text: face.win.cur && face.win.cur.video ? qsTr("%1 of %2  ·  full video").arg(face.win.index + 1).arg(face.win.items.length) : qsTr("%1 of %2  ·  every %3 s").arg(face.win.index + 1).arg(face.win.items.length).arg(face.win.slideSecs) }
                RoundButton { icon: "minus"; tip: qsTr("Faster  ·  ↑"); onClicked: face.win.showSpeed(-1) }
                RoundButton { icon: "plus"; tip: qsTr("Slower  ·  ↓"); onClicked: face.win.showSpeed(1) }
                RoundButton { icon: "close"; tip: qsTr("End  ·  Esc"); onClicked: face.win.stopShow() }
            }
        ]
    }
    readonly property var sections: [{id: "photos", label: qsTr("Photos"), icon: "photos"}, {id: "albums", label: qsTr("Albums"), icon: "albums"}, {id: "favorites", label: qsTr("Favorites"), icon: "heart"}, {id: "videos", label: qsTr("Videos"), icon: "video"}]
    Menu { id: menu; property var act: null; onPicked: a => { if (act) act(a); } }
    Ask { id: ask; onClosed: face.win.refocus() }
}
