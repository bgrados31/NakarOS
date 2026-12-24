import QtQuick
import Nakar.Parts
import Quickshell.Io

// Library: all of the user's photos and videos, kept up to date, plus derived views (groups, albums, memories, search).
// Indexed and watched by `nakar library photos`; thumbnails are generated on demand by `nakar library thumbnails`.
Item {
    id: lib
    required property var win
    property var items: []               // newest to oldest
    property bool ready: false           // initial scan completed
    property var gone: ({})              // deleted here that the watcher has not noticed yet
    readonly property var photos: items.filter(it => !it.video)
    readonly property var videos: items.filter(it => it.video)
    readonly property var shots: items.filter(it => it.shot)
    readonly property var byPath: { const m = {}; for (const it of items) m[it.path] = it; return m; }
    readonly property var favs: win.favs.map(p => byPath[p]).filter(it => it)
    function some(paths) { return paths.map(p => byPath[p]).filter(it => it); }

    Connections {
        target: lib.win
        function onTrashed(paths) { for (const p of paths) lib.gone[p] = true; lib.items = lib.items.filter(it => !lib.gone[it.path]); }
        function onRecovered(paths) { for (const p of paths) delete lib.gone[p]; lib.restart(); }
    }
    function restart() { scan.running = false; Qt.callLater(() => scan.running = true); }
    Process {
        id: scan
        running: true
        command: lib.win.nakar("library", "photos", "--watch")
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line); } catch (e) { return; }
                if (!r.items) return;
                if (r.final) { const seen = {}; for (const it of r.items) if (lib.gone[it.path]) seen[it.path] = true; lib.gone = seen; }
                lib.items = r.items.filter(it => !lib.gone[it.path]).map(it => { it.time = it.taken; return it; });
                if (r.final) lib.ready = true;
            }
        }
        onExited: lib.ready = true
    }

    // ── miniaturas ──
    property var made: ({})              // path|date -> thumbnail, "" if none
    property var waiting: ({})           // path -> cells waiting for it
    function keyOf(it) { return it.path + "|" + (it.mtime || 0); }
    function ask(it, cell) {
        const k = keyOf(it);
        if (k in made) { cell.thumb = made[k] || (it.video ? "" : Format.url(it.path)); return; }
        (waiting[it.path] = waiting[it.path] || []).push(cell);
        if (minis.running) minis.write(JSON.stringify(it.path) + "\n");
    }
    function drop(it, cell) {
        const all = waiting[it.path];
        if (!all) return;
        const left = all.filter(c => c !== cell);
        if (left.length) waiting[it.path] = left; else delete waiting[it.path];
    }
    Process {
        id: minis
        running: true
        stdinEnabled: true
        command: lib.win.nakar("library", "thumbnails")
        onStarted: { for (const p in lib.waiting) write(JSON.stringify(p) + "\n"); }
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line); } catch (e) { return; }
                const it = lib.byPath[r.path] || {path: r.path, mtime: 0, video: lib.win.isVideo(r.path)};
                const url = r.thumb ? Format.url(r.thumb) : "";
                lib.made[lib.keyOf(it)] = url;
                const cells = lib.waiting[r.path] || [];
                delete lib.waiting[r.path];
                for (const c of cells) if (c) c.thumb = url || (it.video ? "" : Format.url(it.path));
            }
        }
    }

    // ── fechas ──
    readonly property var months: [qsTr("January", "lowercase"), qsTr("February", "lowercase"), qsTr("March", "lowercase"), qsTr("April", "lowercase"), qsTr("May", "lowercase"), qsTr("June", "lowercase"), qsTr("July", "lowercase"), qsTr("August", "lowercase"), qsTr("September", "lowercase"), qsTr("October", "lowercase"), qsTr("November", "lowercase"), qsTr("December", "lowercase")]
    function when(it) { const own = byPath[it.path]; return own ? own.time : it.time; }     // photo date, not file mtime
    function cap(s) { return s ? s[0].toUpperCase() + s.slice(1) : s; }
    function monthName(ms) { const d = new Date(ms); return qsTr("%1 %2", "date").arg(cap(months[d.getMonth()])).arg(d.getFullYear()); }
    function dayName(ms) {
        const d = new Date(ms), ago = Format.daysAgo(d, new Date());
        if (ago === 0) return qsTr("Today");
        if (ago === 1) return qsTr("Yesterday");
        const sameYear = d.getFullYear() === new Date().getFullYear();
        return sameYear ? qsTr("%1 %2", "date").arg(cap(Qt.locale().toString(d, "dddd d"))).arg(months[d.getMonth()]) // untranslated
            : qsTr("%1 %2 %3").arg(cap(Qt.locale().toString(d, "dddd d"))).arg(months[d.getMonth()]).arg(d.getFullYear()); // untranslated
    }
    // buckets for a date-sorted list: "year", "month", or "day"
    function sections(list, by) {
        const out = [];
        let key = null;
        list.forEach((it, i) => {
            const d = new Date(it.time), k = by === "year" ? d.getFullYear() : by === "month" ? d.getFullYear() * 12 + d.getMonth() : new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
            if (k !== key) { key = k; out.push({title: by === "year" ? String(d.getFullYear()) : by === "month" ? monthName(it.time) : dayName(it.time), from: i, n: 0, time: it.time}); }
            out[out.length - 1].n++;
        });
        return out;
    }

    // ── folders and albums ──
    function folderTitle(dir) {
        const home = win.homeDir, name = Format.baseName(dir);
        const known = {Pictures: qsTr("Pictures"), Videos: qsTr("Videos"), Downloads: qsTr("Downloads"), Documents: qsTr("Documents"), Desktop: qsTr("Desktop"), Screenshots: qsTr("Screenshots"), Wallpapers: qsTr("Wallpapers")};
        return known[name] || (dir === home ? qsTr("Home folder") : cap(name.replace(/[_-]+/g, " ")));
    }
    readonly property var folders: {
        const m = {};
        for (const it of items) (m[it.dir] = m[it.dir] || {id: "dir:" + it.dir, dir: it.dir, name: folderTitle(it.dir), items: []}).items.push(it);
        return Object.values(m).sort((a, b) => b.items[0].time - a.items[0].time);
    }
    readonly property var albums: win.prefs.albums.map(a => ({id: "own:" + a.name, name: a.name, own: true, items: some(a.items)}))
    function album(id) { return albums.concat(folders).find(a => a.id === id) || null; }
    function uniqueName(name) { const has = n => win.prefs.albums.some(a => a.name === n); let n = name, i = 2; while (has(n)) n = name + " " + i++; return n; }
    function newAlbum(name, paths) { const n = uniqueName(name); win.prefs.albums = [{name: n, items: paths}].concat(win.prefs.albums); return "own:" + n; }
    function editAlbum(name, change) { win.prefs.albums = win.prefs.albums.map(a => a.name === name ? change(Object.assign({}, a)) : a).filter(a => a); }
    function addTo(name, paths) { editAlbum(name, a => { a.items = paths.filter(p => a.items.indexOf(p) < 0).concat(a.items); return a; }); }
    function takeFrom(name, paths) { editAlbum(name, a => { a.items = a.items.filter(p => paths.indexOf(p) < 0); return a; }); }
    function renameAlbum(name, to) { const n = to === name ? to : uniqueName(to); editAlbum(name, a => { a.name = n; return a; }); return "own:" + n; }
    function dropAlbum(name) { win.prefs.albums = win.prefs.albums.filter(a => a.name !== name); }

    // ── memories: this week in previous years, and recent single-day clusters ──
    readonly property var memories: {
        const now = new Date(), out = [], byYear = {};
        for (const it of photos) {
            if (it.shot) continue;
            const d = new Date(it.time), y = now.getFullYear() - d.getFullYear();
            if (y < 1) continue;
            const same = new Date(now.getFullYear(), d.getMonth(), d.getDate());
            if (Math.abs(Format.daysAgo(same, now)) <= 3) (byYear[y] = byYear[y] || []).push(it);
        }
        for (const y in byYear) out.push({title: y === "1" ? qsTr("1 year ago") : qsTr("%1 years ago").arg(y), text: monthName(byYear[y][0].time), items: byYear[y]});
        // a day with many photos is an occasion
        const day = {};
        for (const it of photos) if (!it.shot) { const k = Qt.formatDate(new Date(it.time), "yyyy-MM-dd"); (day[k] = day[k] || []).push(it); }
        const big = Object.values(day).filter(l => l.length >= 12 && Format.daysAgo(new Date(l[0].time), now) > 6).slice(0, 5);
        for (const l of big) out.push({title: dayName(l[0].time).replace(/ de \d+$/, ""), text: qsTr("%1 · %2").arg(Format.plural(l.length, qsTr("photo"), qsTr("photos"))).arg(new Date(l[0].time).getFullYear()), items: l});
        return out.slice(0, 8);
    }

    // ── search: name, folder, camera, month, year, and keywords "video", "screenshot", "favorite" ──
    function exists(it) {
        if (it.exists === undefined) {
            const d = new Date(it.time);
            it.exists = Format.fold([it.name, Format.pretty(it.dir, win.homeDir), folderTitle(it.dir), it.camera, months[d.getMonth()], d.getFullYear(), Qt.locale().toString(d, "dddd"), it.video ? "video" : "photo", it.shot ? "captura pantalla" : ""].join(" ")); // untranslated
        }
        return it.exists;
    }
    function search(q) {
        const words = Format.fold(q).split(/\s+/).filter(w => w && w !== "de");
        if (!words.length) return [];
        return items.filter(it => { const h = exists(it); return words.every(w => h.indexOf(w.replace(/s$/, "")) >= 0 || (/^favorit/.test(w) && win.isFav(it.path))); });
    }
}
