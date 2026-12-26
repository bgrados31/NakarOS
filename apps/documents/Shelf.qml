import QtQuick
import Quickshell.Io
import Nakar.Parts
import Nakar.Files

// Available documents: recently opened and those in Documents, Downloads, and Desktop, grouped by date. Indexed and watched by
// `nakar documents recent`. `reading` are documents left in progress.
Item {
    id: shelf
    required property var app
    property var blocks: []
    property int total: 0
    property bool ready: false
    property bool more: false
    property string query: ""
    signal changed()
    property string folder: ""                   // only files in this folder
    onFolderChanged: build()
    property bool today: false                   // only the ones opened today
    onTodayChanged: build()
    property bool loose: false                   // in one list, without the headings of each day
    onLooseChanged: build()
    property var all: []                         // all of them, most recently touched first
    property var reading: []
    readonly property var counts: { const c = {}; all.forEach(e => c[e.group] = (c[e.group] || 0) + 1); return c; }

    Process {
        id: watch
        running: true
        command: shelf.app.nakar("documents", "recent", "--watch")
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line); } catch (e) { return; }
                shelf.all = (r.items || []).map(shelf.named);
                shelf.ready = true;
                shelf.build();
            }
        }
    }
    function reload() { build(); }
    readonly property var groups: ({ pdf: "pdf", docx: "text", doc: "text", odt: "text", rtf: "text", docm: "text", dotx: "text", txt: "text", md: "text", xlsx: "sheet", xlsm: "sheet", xls: "sheet", ods: "sheet", csv: "sheet", tsv: "sheet",
                                      pptx: "slides", ppt: "slides", odp: "slides", ppsx: "slides", pps: "slides" })
    function named(i) {
        const e = Entry.make(i.name, i.path, false, i.size, i.mtime);
        e.cat = "doc"; e.group = groups[e.suffix] || "text"; e.used = i.opened || 0; e.when = i.when || Math.max(e.used, e.mtime); e.why = i.why || "";
        e.meta = Format.pretty(i.dir, app.homeDir);
        return e;
    }
    function build() {
        const q = Format.fold(app.query.trim()), tab = app.tab, stars = app.prefs.get("stars") || [], places = app.prefs.get("places") || {};
        let list = all.filter(e => (tab === "all" || (tab === "star" ? stars.indexOf(e.path) >= 0 : e.group === tab)) && (!folder || e.path.startsWith(folder + "/")) && (!q || Format.fold(e.name).indexOf(q) >= 0));
        const now = new Date(), day = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
        if (today) list = list.filter(e => e.used >= day);
        const bands = [[qsTr("Today"), day], [qsTr("Yesterday"), day - 864e5], [qsTr("This week"), day - 6 * 864e5], [qsTr("This month"), day - 30 * 864e5], [qsTr("Earlier"), -1]];
        const out = bands.map(b => ({ title: b[0], items: [] }));
        list.forEach(e => out[bands.findIndex(b => e.when >= b[1])].items.push(e));
        blocks = q || loose || tab === "star" ? [{ title: "", items: list }].filter(b => b.items.length) : out.filter(b => b.items.length);
        total = list.length;
        query = q;
        reading = all.filter(e => { const p = places[e.path]; return p && p.of > 1 && p.page > 0 && !p.end; }).sort((a, b) => places[b.path].t - places[a.path].t).slice(0, 6)
            .map(e => Object.assign({}, e, { page: places[e.path].page, of: places[e.path].of }));
        changed();
        mini.ask(reading);
    }
    Thumbs { id: mini; engine: shelf.app.engine }
    function picture(e) { return mini.picture(e); }
    function askThumbs(entries) { mini.ask(entries); }
}
