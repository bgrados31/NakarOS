import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre
import ".."

// The Player face in NakarOS: the music library, with now playing in a bottom island and "Playing" full window.
// Keys: Ctrl+1…5 section · Ctrl+F search · ↑ ↓ and Enter through tracks · Ctrl+↑ ↓ volume · Ctrl+A all · C queue · T lyrics.
Item {
    id: face
    required property var win
    readonly property bool library: true
    readonly property alias lib: libraryView
    readonly property alias now: now
    readonly property alias menu: menu
    readonly property alias ask: ask
    readonly property real toastY: height - (dock.shown ? 140 : 74)
    property string tab: "listen"
    property string open: ""              // open album, artist, playlist, or genre
    property var trail: []                // navigation path taken to get here
    readonly property var thing: open.startsWith("genre:") ? libraryView.genres.find(g => g.id === open) || null : open ? libraryView.find(open) || null : null
    readonly property string query: find.text.trim()
    readonly property var found: query ? libraryView.search(query) : null
    readonly property var cur: win.cur ? libraryView.byPath[win.curPath] || null : null
    readonly property string cover: win.cover || (cur && cur.cover ? Format.url(cur.cover) : "")
    readonly property string seed: win.tagAlbum || win.shownTitle || "Nakar" // untranslated
    readonly property bool narrow: width < 640
    readonly property bool songsUp: !query && !thing && tab === "songs"
    readonly property var list: !win.home ? now.queue : query ? hits : thing ? detail : songsUp ? all : null      // currently visible tracks
    onThingChanged: Qt.callLater(lost)
    function lost() { if (open && !thing && libraryView.ready) back(); }      // deleted while being viewed

    function go(id) { find.text = ""; open = ""; trail = []; tab = id; for (const l of [all, detail, hits]) l.clearPick(); }
    function show(t) { if (t.kind === "song") return play(t); trail = trail.concat([open]); open = t.id; detail.clearPick(); detail.cursor = -1; detail.toTop(); find.text = ""; win.home = true; win.refocus(); }
    function back() { if (!win.home) win.home = true; else if (query) find.text = ""; else if (open) { const l = trail.slice(); open = l.pop() || ""; trail = l; } win.refocus(); }
    function play(t, mixed) { win.playList(t.items, -1, t.id, t.title, mixed); }
    function playFrom(songs, i, id, name) { if (songs[i].path === win.curPath && win.listId === id) win.toggle(); else win.playList(songs, i, id, name); }
    function mixAll() { win.playList(libraryView.items, -1, "all", qsTr("All your music"), true); }

    // ── menus ──
    function run(from, x, y, list, act) { menu.act = act; if (from) menu.openFrom(from, list, true); else menu.openAt(x, y, list); }
    function askList(paths) { ask.ask(qsTr("New playlist"), "", n => libraryView.newList(n, paths), qsTr("Create"), false, true); }
    function toList(songs, from, x, y) {
        const paths = songs.map(it => it.path);
        run(from, x, y, [{label: qsTr("New playlist…"), act: "new", icon: "plus"}].concat(libraryView.own.length ? [{sep: true}] : [], libraryView.own.map(l => ({label: l.name, act: l.name, icon: "playlist"}))), act => { if (act === "new") askList(paths); else libraryView.addTo(act, paths); if (list) list.clearPick(); });
    }
    function songMenu(songs, i, x, y, extra) {
        const one = songs.length === 1 ? songs[0] : null, paths = songs.map(it => it.path), fav = paths.every(p => win.isFav(p)), al = one ? libraryView.albumOf[one.path] : null, who = one ? libraryView.names(one)[0] : "";
        run(null, x, y, [{label: qsTr("Play next"), act: "next", icon: "next"}, {label: qsTr("Add to end of queue"), act: "last", icon: "playlist"}, {label: qsTr("Add to playlist…"), act: "list", icon: "plus"},
            {label: fav ? qsTr("Remove from favorites") : qsTr("Favorite"), act: "fav", icon: fav ? "heartFill" : "heart"}, {sep: true},
            al && al.id !== open && {label: qsTr("Go to album"), act: "album", icon: "disc"}, who && {label: qsTr("Go to artist"), act: "artist", icon: "person"}, one && {label: qsTr("Edit tags"), act: "tags", icon: "pencil"}, one && {label: qsTr("Show in folder"), act: "where", icon: "folder"}, {sep: true}]
            .concat(extra || []).concat([{label: qsTr("Move to Trash"), act: "trash", icon: "trash", danger: true, key: qsTr("Del")}]).filter(e => e), act => {
            if (act === "next") { win.queueNext(songs); win.say(qsTr("Playing next")); }
            else if (act === "last") { win.queueLast(songs); win.say(qsTr("Added to end of queue")); }
            else if (act === "list") toList(songs, null, menu.lastX, menu.lastY);
            else if (act === "fav") win.setFav(paths, !fav);
            else if (act === "album") show(al);
            else if (act === "artist") show(libraryView.artists.find(a => Format.fold(a.title) === Format.fold(who)));
            else if (act === "tags") win.editTagsOf(one.path);
            else if (act === "where") Quickshell.execDetached(win.nakar("show", one.path));
            else if (act === "out") libraryView.setList(thing.name, thing.items.filter(it => paths.indexOf(it.path) < 0).map(it => it.path));
            else if (act === "drop") win.queueDrop(i);
            else if (act === "trash") win.trash(paths);
        });
    }
    function thingMenu(t, from, x, y) {
        if (t.kind === "song") return songMenu(t.items, 0, x, y);
        run(from, x, y, [{label: qsTr("Listen"), act: "play", icon: "play"}, {label: qsTr("Shuffle"), act: "mix", icon: "shuffle"}, {label: qsTr("Play next"), act: "next", icon: "next"}, {label: qsTr("Add to end of queue"), act: "last", icon: "playlist"}, {label: qsTr("Add to playlist…"), act: "list", icon: "plus"}]
            .concat(t.name ? [{sep: true}, {label: qsTr("Rename"), act: "name", icon: "rename"}, {label: qsTr("Remove playlist"), act: "drop", icon: "trash", danger: true}] : []), act => {
            if (act === "play") play(t, false); else if (act === "mix") play(t, true);
            else if (act === "next") { win.queueNext(t.items); win.say(qsTr("Playing next")); }
            else if (act === "last") { win.queueLast(t.items); win.say(qsTr("Added to end of queue")); }
            else if (act === "list") toList(t.items, null, menu.lastX, menu.lastY);
            else if (act === "name") ask.ask(qsTr("Rename"), t.name, n => { if (n !== t.name) { libraryView.renameList(t.name, n); if (open === t.id) { trail = []; open = ""; tab = "lists"; } } }, qsTr("Change"), false, true);
            else if (act === "drop") ask.confirm(qsTr("Remove \"%1\"").arg(t.name), qsTr("Songs won't be deleted. The playlist will be moved to Trash."), () => { if (open === t.id) back(); libraryView.dropList(t.name); }, qsTr("Remove"));
        });
    }
    function nowMenu(from) {
        const sleep = [[qsTr("Stop in 15 minutes"), 15], [qsTr("Stop in 30 minutes"), 30], [qsTr("Stop in 45 minutes"), 45], [qsTr("Stop in 1 hour"), 60], [qsTr("Stop after this song"), -1]];
        run(from, 0, 0, [{label: qsTr("Add to playlist…"), act: "list", icon: "plus"}, {label: qsTr("Edit tags"), act: "tags", icon: "pencil", key: "E"}, {label: qsTr("Show in folder"), act: "where", icon: "folder"}, {sep: true}]
            .concat(sleep.map(s => ({label: s[0], act: "s" + s[1], icon: "timer"})))
            .concat(win.sleeping ? [{label: qsTr("Turn off timer"), act: "s0", icon: "close"}] : []), act => {
            if (act === "list") toList([cur || win.cur], from, 0, 0);
            else if (act === "tags") win.editTags();
            else if (act === "where") win.reveal();
            else { win.setSleep(Number(act.slice(1))); win.say(win.sleeping ? qsTr("Music will stop: %1").arg(win.sleepText.toLowerCase()) : qsTr("Sleep timer off")); }
        });
    }
    function sortMenu(from) { run(from, 0, 0, libraryView.orders.map(o => ({label: o.label, act: o.id, on: win.prefs.sort === o.id})), act => { win.prefs.sort = act; win.savePrefs(); all.toTop(); }); }

    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier;
        if (menu.visible) {
            if (k === Qt.Key_Escape) menu.close(); else if (k === Qt.Key_Down) menu.step(1); else if (k === Qt.Key_Up) menu.step(-1); else if (k === Qt.Key_Return || k === Qt.Key_Enter) menu.activate();
            return true;
        }
        if (ctrl && k >= Qt.Key_1 && k <= Qt.Key_5) { win.home = true; go(sections[k - Qt.Key_1].id); }
        else if (ctrl && k === Qt.Key_F) { win.home = true; find.start(); }
        else if (ctrl && (k === Qt.Key_Up || k === Qt.Key_Down)) win.setVolume(win.out.volume + (k === Qt.Key_Up ? 0.05 : -0.05));
        else if (ctrl && k === Qt.Key_Z) win.undoTrash();
        else if (k === Qt.Key_C && !ctrl) { if (win.home) { now.panel = "queue"; win.home = false; } else now.panel = now.panel === "queue" ? "" : "queue"; }
        else if (k === Qt.Key_T && !ctrl) { if (win.home) { now.panel = "lyrics"; win.home = false; } else now.panel = now.panel === "lyrics" ? "" : "lyrics"; }
        else if (k === Qt.Key_Delete && win.home && list && list.pickedCount) win.trash(list.chosen().map(it => it.path));
        else if (list && list.key(k, mods)) return true;
        else if ((k === Qt.Key_Escape || k === Qt.Key_Backspace) && (!win.home || query || open)) back();
        else return k === Qt.Key_Escape || k === Qt.Key_Q || ((k === Qt.Key_Up || k === Qt.Key_Down) && win.home);
        return true;
    }

    Music { id: libraryView; win: face.win; onReadyChanged: face.win.restore(byPath) }
    Connections {
        target: face.win
        function onTrashed(paths) { libraryView.forget(paths); }
        function onRecovered(paths) { libraryView.recall(paths); }
    }
    readonly property var sections: [{id: "listen", label: qsTr("Listen"), icon: "home"}, {id: "songs", label: qsTr("Songs"), icon: "music"}, {id: "albums", label: qsTr("Albums"), icon: "disc"}, {id: "artists", label: qsTr("Artists"), icon: "people"}, {id: "lists", label: qsTr("Playlists"), icon: "playlist"}]
    readonly property real foot: dock.shown ? 68 + 2 * Theme.rim : Theme.rim

    Shell {
        id: shell
        backdrop: Tide { anchors.fill: parent; visible: !face.win.home; source: face.cover; seed: face.seed; running: face.win.playing; level: face.win.player.duration > 0 ? face.win.pos / face.win.player.duration : 0 }
        Item {
            anchors.fill: parent
            visible: face.win.home
            Listen { anchors.fill: parent; visible: !face.query && !face.open && face.tab === "listen" && libraryView.items.length > 0; win: face.win; lib: libraryView; bottom_: face.foot; onOpened: t => face.show(t); onPlayed: t => face.play(t); onPicked: (t, i) => face.playFrom(t.items, i, t.id, t.title); onMixed: face.mixAll(); onMenu: (t, x, y) => face.thingMenu(t, null, x, y) }
            Tracks {
                id: all
                anchors.fill: parent; visible: face.songsUp && libraryView.items.length > 0
                win: face.win; songs: visible ? libraryView.sorted(face.win.prefs.sort) : []
                topMargin: Theme.under + 8; bottomMargin: face.foot
                hintOf: face.win.prefs.sort === "plays" ? it => (face.win.plays[it.path] || 0) + " ×" : null
                onPlayed: i => face.playFrom(songs, i, "all", qsTr("All your music"))
                onMenu: (it, i, x, y) => face.songMenu(picked[it.path] ? chosen() : [it], i, x, y)
            }
            Covers {
                anchors.fill: parent; visible: !face.query && !face.open && (face.tab === "albums" || face.tab === "artists" || face.tab === "lists")
                win: face.win; bottom_: face.foot
                things: face.tab === "albums" ? libraryView.albums : face.tab === "artists" ? libraryView.artists : libraryView.lists
                onOpened: t => face.show(t); onPlayed: t => face.play(t); onMenu: (t, x, y) => face.thingMenu(t, null, x, y)
            }
            Detail {
                id: detail
                anchors.fill: parent; visible: !face.query && !!face.thing
                win: face.win; lib: libraryView
                thing: face.thing; albums: thing && thing.kind === "artist" ? libraryView.albumsOf(thing) : []
                onPlayed: i => face.playFrom(songs, i, thing.id, thing.title)
                onPlayAll: mixed => face.play(thing, mixed)
                onOpenedAlbum: a => face.show(a); onPlayedAlbum: a => face.play(a)
                onMoved: (a, b) => { const l = songs.map(it => it.path); l.splice(b, 0, l.splice(a, 1)[0]); libraryView.setList(thing.name, l); }
                onMore: from => face.thingMenu(thing, from, 0, 0)
                onMenu: (it, i, x, y) => face.songMenu(picked[it.path] ? chosen() : [it], i, x, y, movable ? [{label: qsTr("Remove from playlist"), act: "out", icon: "minus"}] : [])
            }
            Tracks {
                id: hits
                anchors.fill: parent; visible: !!face.found && (face.found.songs.length > 0 || face.found.things.length > 0)
                win: face.win; songs: face.found ? face.found.songs.slice(0, 300) : []
                topMargin: Theme.under; bottomMargin: face.foot
                header: Shelf { width: hits.width; win: face.win; title: qsTr("Artists, albums and playlists"); things: face.found ? face.found.things : []; want: 140; onOpened: t => face.show(t); onPlayed: t => face.play(t); onMenu: (t, x, y) => face.thingMenu(t, null, x, y) }
                onPlayed: i => face.playFrom(songs, i, "find", "«" + face.query + "»")
                onMenu: (it, i, x, y) => face.songMenu(picked[it.path] ? chosen() : [it], i, x, y)
            }
            Blank { visible: libraryView.ready && !libraryView.items.length && !face.query && face.tab !== "lists"; icon: "music"; title: qsTr("No music yet"); text: qsTr("Save songs in your Music folder and they'll appear here automatically with their artwork."); action: qsTr("Open file…"); onClicked: face.win.chooseFile() }
            Blank { visible: !!face.found && !hits.visible; icon: "search"; title: qsTr("Nothing matches \"%1\"").arg(face.query); text: qsTr("Try a title, artist, album, genre or year.") }
            Say { visible: !libraryView.ready && !libraryView.items.length; anchors.centerIn: parent; quiet: true; text: qsTr("Scanning your music…") }
        }
        NowPlaying {
            id: now
            anchors.fill: parent; visible: !face.win.home
            win: face.win; lib: libraryView
            cover: face.cover; seed: face.seed
            onQueueMenu: (it, i, x, y) => face.songMenu([it], i, x, y, face.win.pool ? [{label: qsTr("Remove from queue"), act: "drop", icon: "minus"}] : [])
            onAlbumAsked: { const a = libraryView.albumOf[face.win.curPath]; if (a) face.show(a); }
            onArtistAsked: { const n = face.cur ? libraryView.names(face.cur)[0] : ""; const a = libraryView.artists.find(a => Format.fold(a.title) === Format.fold(n)); if (a) face.show(a); }
        }
        islands: [
            TopBar {
                id: bar
                win: face.win; behind: shell.behind
                icon: "music"
                back: !face.win.home || face.query !== "" || face.open !== ""
                title: !face.win.home ? qsTr("Now playing") : face.query ? qsTr("Search") : face.thing ? face.thing.title : qsTr("Player")
                detail: !face.win.home ? face.win.listName || (face.win.dir ? Format.baseName(face.win.dir) : "") : face.win.sleeping ? qsTr("Stops in: %1").arg(face.win.sleepText.toLowerCase()) : ""
                onBackClicked: face.back()
                Item {
                    visible: face.win.home && !face.narrow
                    width: visible ? secs.implicitWidth + 8 : 0; height: 44
                    Glass { anchors.fill: parent; behind: shell.behind }
                    Segments { id: secs; x: 4; y: 4; compact: bar.width < 1120; mini: bar.width < 860; options: face.sections; current: face.query || face.open ? "" : face.tab; onPicked: id => face.go(id) }
                }
                tools: [
                    SearchPill { id: find; visible: face.win.home; hint: qsTr("Search your music"); wide: Math.min(230, bar.width * 0.36); onDone: face.win.refocus(); onAccepted: { face.win.refocus(); if (hits.count) { hits.cursor = 0; } } onTextChanged: hits.toTop() },
                    RoundButton { id: sorter; visible: face.win.home && face.songsUp; icon: "sort"; tip: qsTr("Sort"); onClicked: face.sortMenu(sorter) },
                    RoundButton { visible: face.win.home && !face.query && !face.open && face.tab === "lists"; icon: "plus"; tip: qsTr("New playlist"); onClicked: face.askList([]) },
                    RoundButton { visible: !face.win.home; icon: "lines"; on: now.panel === "lyrics"; tip: qsTr("Lyrics  ·  T"); onClicked: now.panel = now.panel === "lyrics" ? "" : "lyrics" },
                    RoundButton { visible: !face.win.home; icon: "playlist"; on: now.panel === "queue"; tip: qsTr("Up next  ·  C"); onClicked: now.panel = now.panel === "queue" ? "" : "queue" },
                    RoundButton { id: more; visible: !face.win.home && !!face.win.cur; icon: face.win.sleeping ? "timer" : "more"; on: face.win.sleeping; tip: face.win.sleeping ? qsTr("Stops in: %1").arg(face.win.sleepText.toLowerCase()) : qsTr("More"); onClicked: face.nowMenu(more) }
                ]
            },
            // in a narrow window, sections move down above now playing
            ActionBar {
                behind: shell.behind; rise: dock.shown ? 68 + 2 * Theme.rim : Theme.rim
                shown: face.narrow && face.height >= 420 && face.win.home && !(face.list && face.list.pickedCount)
                Segments { height: parent.height; compact: true; mini: face.width < 400; options: face.sections; current: face.open ? "" : face.tab; onPicked: id => face.go(id) }
            },
            ActionBar {
                id: act
                readonly property var from: face.win.home ? face.list : null
                behind: shell.behind; rise: dock.shown ? 68 + 2 * Theme.rim : Theme.rim
                shown: !!from && from.pickedCount > 0
                RoundButton { icon: "close"; tip: qsTr("Clear selection  ·  Esc"); onClicked: act.from.clearPick() }
                Say { anchors.verticalCenter: parent.verticalCenter; strong: 640; rightPadding: 12; text: act.from ? Format.plural(act.from.pickedCount, qsTr("selected", "feminine"), qsTr("selected", "feminine plural")) : "" }
                RoundButton { icon: "play"; label: face.narrow ? "" : qsTr("Listen"); onClicked: { const l = act.from.chosen(); act.from.clearPick(); face.win.playList(l, 0, "pick", qsTr("Your selection")); } }
                RoundButton { icon: "next"; label: face.narrow ? "" : qsTr("Up next"); onClicked: { face.win.queueNext(act.from.chosen()); act.from.clearPick(); face.win.say(qsTr("Playing next", "plural")); } }
                RoundButton { id: toOne; icon: "plus"; label: face.narrow ? "" : qsTr("Playlist", "short"); onClicked: face.toList(act.from.chosen(), toOne, 0, 0) }
                RoundButton { icon: "heart"; label: face.narrow ? "" : qsTr("Favorites"); onClicked: { face.win.setFav(act.from.chosen().map(it => it.path), true); act.from.clearPick(); } }
                RoundButton { icon: "trash"; danger: true; tip: qsTr("Move to Trash"); onClicked: face.win.trash(act.from.chosen().map(it => it.path)) }
            },
            Dock { id: dock; win: face.win; behind: shell.behind; cover: face.cover; seed: face.seed; shown: face.win.home && !!face.win.cur; onOpened: face.win.home = false; onQueueAsked: { now.panel = "queue"; face.win.home = false; } }
        ]
    }
    Menu { id: menu; property var act: null; onPicked: a => { if (act) act(a); } }
    Ask { id: ask; onClosed: face.win.refocus() }
}
