import QtQuick
import Nakar.Parts
import Quickshell.Io

// The user's music, kept up to date: tracks, albums, artists, playlists, and search. `nakar library music` reads and watches it.
// Playlists are .m3u8 files in Música/Listas; Favorites, Most played, and Recently added are generated automatically.
Item {
    id: lib
    required property var win
    property var items: []
    property bool ready: false
    property var gone: ({})
    readonly property var byPath: { const m = {}; for (const it of items) m[it.path] = it; return m; }
    function some(paths) { return paths.map(p => byPath[p]).filter(it => it); }

    Process {
        id: scan
        running: true
        command: lib.win.nakar("library", "music", "--watch")
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line); } catch (e) { return; }
                if (!r.items) return;
                if (r.final) { const still = {}; for (const it of r.items) if (lib.gone[it.path]) still[it.path] = true; lib.gone = still; }
                lib.items = r.items.filter(it => !lib.gone[it.path]);
                if (r.final) lib.ready = true;
            }
        }
        onExited: lib.ready = true
    }
    function forget(paths) { for (const p of paths) gone[p] = true; items = items.filter(it => !gone[it.path]); }
    function recall(paths) { for (const p of paths) delete gone[p]; scan.running = false; Qt.callLater(() => scan.running = true); }

    // ── canciones ──
    function by(...keys) { return (a, b) => { for (const k of keys) { const x = a[k], y = b[k], r = typeof x === "string" ? Format.fold(x).localeCompare(Format.fold(y)) : x - y; if (r) return r; } return 0; }; }
    readonly property var orders: [{id: "title", label: qsTr("Title")}, {id: "artist", label: qsTr("Artist")}, {id: "album", label: qsTr("Album")}, {id: "new", label: qsTr("Recently added")}, {id: "plays", label: qsTr("Most played")}, {id: "dur", label: qsTr("Duration")}]
    function sorted(id) {
        const l = items.slice();
        if (id === "new") return l.sort((a, b) => b.mtime - a.mtime);
        if (id === "plays") return l.sort((a, b) => (win.plays[b.path] || 0) - (win.plays[a.path] || 0) || by("title")(a, b));
        if (id === "dur") return l.sort((a, b) => b.dur - a.dur);
        return l.sort(id === "artist" ? by("artist", "album", "disc", "track", "title") : id === "album" ? by("album", "disc", "track", "title") : by("title", "artist"));
    }

    // ── albums and artists ──
    readonly property var albums: {
        const m = {};
        for (const it of items) {
            if (!it.album) continue;
            const k = Format.fold(it.album) + "|" + Format.fold(it.albumArtist || it.dir);
            (m[k] = m[k] || {id: "album:" + k, kind: "album", title: it.album, items: []}).items.push(it);
        }
        const out = Object.values(m);
        for (const a of out) {
            a.items.sort(by("disc", "track", "name"));
            const f = a.items[0], same = a.items.every(it => it.artist === f.artist);
            a.artist = f.albumArtist || (same ? f.artist : qsTr("Various artists"));
            a.text = a.artist || qsTr("Unknown artist");
            a.year = f.year || 0;
            a.cover = (a.items.find(it => it.cover) || f).cover;
            a.time = a.items.reduce((t, it) => Math.max(t, it.mtime), 0);
        }
        return out.sort(by("title"));
    }
    readonly property var albumOf: { const m = {}; for (const a of albums) for (const it of a.items) m[it.path] = a; return m; }
    function names(it) { return (it.artist || it.albumArtist || "").split(/\s*;\s*|\s+feat\.?\s+|\s+ft\.?\s+|\s+\/\s+/i).map(s => s.trim()).filter(s => s); }
    readonly property var artists: {
        const m = {};
        for (const it of items) for (const n of names(it)) { const k = Format.fold(n); (m[k] = m[k] || {id: "artist:" + k, kind: "artist", title: n, items: []}).items.push(it); }
        const out = Object.values(m);
        for (const a of out) {
            a.items.sort(by("album", "disc", "track", "title"));
            a.cover = (a.items.find(it => it.cover && Format.fold(it.albumArtist) === Format.fold(a.title)) || a.items.find(it => it.cover) || a.items[0]).cover;
            a.text = Format.plural(a.items.length, qsTr("song"), qsTr("songs"));
        }
        return out.sort(by("title"));
    }
    function albumsOf(artist) { const has = {}; for (const it of artist.items) { const a = albumOf[it.path]; if (a) has[a.id] = a; } return Object.values(has).sort((a, b) => b.year - a.year); }

    // ── listas ──
    property var own: []                 // { name, path, count, mtime, items: [rutas] }
    readonly property var auto_: [
        {id: "list:favs", kind: "list", auto: true, title: qsTr("Favorites"), icon: "heartFill", items: some(win.favs)},
        {id: "list:plays", kind: "list", auto: true, title: qsTr("Most played"), icon: "bolt", items: items.filter(it => (win.plays[it.path] || 0) > 1).sort((a, b) => win.plays[b.path] - win.plays[a.path]).slice(0, 50)},
        {id: "list:new", kind: "list", auto: true, title: qsTr("Recently added"), icon: "clock", items: sorted("new").slice(0, 50)}
    ]
    readonly property var lists: auto_.concat(own.map(l => ({id: "list:own:" + l.name, kind: "list", name: l.name, title: l.name, icon: "playlist", items: some(l.items)}))).map(l => {
        l.text = Format.plural(l.items.length, qsTr("song"), qsTr("songs"));
        l.cover = l.items.length && !l.auto ? (l.items.find(it => it.cover) || l.items[0]).cover : "";
        return l;
    })
    // one at a time: read the playlists, and what is in each one
    property var jobs: []
    property bool busy: false
    function job(args, done) { jobs.push({args: args, done: done}); if (!busy) next(); }
    function next() { busy = jobs.length > 0; if (!busy) return; worker.command = win.nakar("library", ...jobs[0].args); worker.running = true; }
    Process {
        id: worker
        property string said: ""
        stdout: StdioCollector { onStreamFinished: worker.said = text }
        onStarted: said = ""
        onExited: code => { const j = lib.jobs.shift(); let r = null; try { r = JSON.parse(said); } catch (e) {} if (j.done) j.done(r, code); Qt.callLater(lib.next); }
    }
    function readLists() {
        job(["lists"], r => {
            const all = r && r.lists ? r.lists : [], out = [];
            if (!all.length) own = [];
            all.forEach((l, i) => job(["list", l.name], c => { out.push(Object.assign({items: c && c.items ? c.items : []}, l)); if (out.length === all.length) own = out; }));
        });
    }
    Component.onCompleted: readLists()
    function saveList(name, paths, done) { job(["list-save", name, ...paths], (r, code) => { if (code) win.say(qsTr("Couldn't save playlist")); else if (done) done(); }); readLists(); }
    function newList(name, paths) {
        let n = name, i = 2;
        while (own.some(l => Format.fold(l.name) === Format.fold(n))) n = name + " " + i++;
        saveList(n, paths, () => win.say(paths.length ? qsTr("Saved to \"%1\"").arg(n) : qsTr("Playlist created")));
        return "list:own:" + n;
    }
    function addTo(name, paths) {
        const l = own.find(l => l.name === name);
        if (!l) return;
        const more = paths.filter(p => l.items.indexOf(p) < 0);
        if (!more.length) return win.say(qsTr("Already in \"%1\"").arg(name));
        saveList(name, l.items.concat(more), () => win.say(more.length === 1 ? qsTr("1 song added to \"%1\"").arg(name) : qsTr("%1 songs added to \"%2\"").arg(more.length, name)));
    }
    function setList(name, paths) { own = own.map(l => l.name === name ? Object.assign({}, l, {items: paths}) : l); saveList(name, paths); }
    function renameList(name, to) { job(["list-name", name, to], (r, code) => { if (code) win.say(qsTr("A playlist with that name already exists")); }); readLists(); }
    function dropList(name) { job(["list-delete", name], (r, code) => win.say(code ? qsTr("Couldn't remove") : qsTr("Playlist removed · moved to Trash"))); readLists(); }

    function find(id) { return id.startsWith("album:") ? albums.find(a => a.id === id) : id.startsWith("artist:") ? artists.find(a => a.id === id) : lists.find(l => l.id === id); }

    // ── to start ──
    readonly property var recentThings: {
        // recently played, grouped: once per album
        const seen = {}, out = [];
        for (const r of win.recent) {
            const it = byPath[r.path];
            if (!it) continue;
            const a = albumOf[it.path], id = a && a.items.length > 1 ? a.id : it.path;
            if (seen[id]) continue;
            seen[id] = true;
            out.push(id === it.path ? {id: "song:" + it.path, kind: "song", title: it.title, text: it.artist, cover: it.cover, items: [it]} : a);
        }
        return out.slice(0, 16);
    }
    readonly property var newAlbums: albums.slice().sort((a, b) => b.time - a.time).slice(0, 16)
    // played a lot and not heard in over a month
    readonly property var forgotten: {
        const last = {};
        for (const r of win.recent) last[r.path] = r.time;
        const old = Date.now() - 30 * 86400000;
        return albums.filter(a => a.items.some(it => win.plays[it.path] > 1) && a.items.every(it => !(last[it.path] > old))).slice(0, 16);
    }
    readonly property var genres: {
        const m = {};
        for (const it of items) if (it.genre) { const k = Format.fold(it.genre); (m[k] = m[k] || {id: "genre:" + k, kind: "genre", title: it.genre, icon: "music", items: []}).items.push(it); }
        return Object.values(m).filter(g => g.items.length >= 5).sort((a, b) => b.items.length - a.items.length).slice(0, 12).map(g => { g.text = Format.plural(g.items.length, qsTr("song"), qsTr("songs")); return g; });
    }

    // ── search ──
    function exists(it) { if (it.exists === undefined) it.exists = Format.fold([it.title, it.artist, it.album, it.albumArtist, it.genre, it.year || "", it.name].join(" ")); return it.exists; }
    function search(q) {
        const words = Format.fold(q).split(/\s+/).filter(w => w), first = words.join(" ");
        const hit = t => { const f = Format.fold(t); return words.every(w => f.indexOf(w) >= 0); };
        const score = it => { const t = Format.fold(it.title); return t.startsWith(first) ? 0 : t.indexOf(first) >= 0 ? 1 : 2; };
        return {songs: items.filter(it => { const h = exists(it); return words.every(w => h.indexOf(w) >= 0); }).sort((a, b) => score(a) - score(b) || by("title")(a, b)),
            things: artists.filter(a => hit(a.title)).slice(0, 6).concat(albums.filter(a => hit(a.title)).slice(0, 10), lists.filter(l => hit(l.title) && l.items.length).slice(0, 6))};
    }
    function span(list) { const m = Math.round(list.reduce((t, it) => t + (it.dur || 0), 0) / 60000); return m < 1 ? "" : m < 60 ? m + " min" : Math.floor(m / 60) + " h " + (m % 60 ? m % 60 + " min" : ""); }
}
