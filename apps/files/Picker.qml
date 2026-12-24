import QtQuick
import Nakar.Parts
import Quickshell
import Quickshell.Io

// When another app requests "Open..." or "Save as...", this window becomes that dialog. Launched by `nakar files picker`
// with NAKAR_CHOOSE* env vars; the result goes to a file, { paths, filter }, and closing without picking cancels.
Item {
    id: pick
    required property var app
    function env(k) { return Quickshell.env("NAKAR_CHOOSE" + k) || ""; }
    readonly property string mode: env("")                        // open | save | folder
    readonly property bool active: mode !== ""
    readonly property bool many: env("_SEVERAL") === "1"
    readonly property string heading: env("_TITLE") || (mode === "save" ? qsTr("Save as") : mode === "folder" ? qsTr("Choose a folder") : qsTr("Open"))
    readonly property string word: env("_ACCEPT").replace(/_/g, "").trim().toUpperCase() || (mode === "save" ? qsTr("SAVE") : mode === "folder" ? qsTr("SELECT") : qsTr("OPEN"))
    readonly property var filters: { try { return JSON.parse(env("_FILTERS") || "[]"); } catch (e) { return []; } }
    property int filter: Math.max(0, Math.min(filters.length - 1, parseInt(env("_FILTER")) || 0))
    onFilterChanged: app.listing.soon()
    property string name: env("_NAME")
    onNameChanged: replacing = ""
    property string replacing: ""                                  // already exists: confirming again replaces it
    signal wantsName()

    readonly property var pattern: {
        const g = filters[filter] ? filters[filter].globs || [] : [];
        if (!g.length || g.indexOf("*") >= 0) return null;
        return new RegExp("^(?:" + g.map(x => x.replace(/[.+^${}()|\\]/g, "\\$&").replace(/\*/g, ".*").replace(/\?/g, ".")).join("|") + ")$", "i");
    }
    function shows(e) { return !active || e.isDir || (mode !== "folder" && (!pattern || pattern.test(e.name))); }
    readonly property var chosen: app.sel.entries.filter(e => mode === "folder" ? e.isDir : !e.isDir && !e.broken)
    readonly property string summary: chosen.length > 1 ? Format.plural(chosen.length, qsTr("file"), qsTr("files")) : chosen.length ? chosen[0].name : mode === "folder" ? app.places.label(app.dir) : qsTr("Choose a file")
    // when saving, highlighting a file copies its name
    Connections { target: pick.app.sel; enabled: pick.mode === "save"; function onOneChanged() { const e = pick.app.sel.one; if (e && !e.isDir) pick.name = e.name; } }

    FileView { id: out; path: pick.active ? pick.env("_OUTPUT") : ""; printErrors: false; atomicWrites: true; onSaved: Qt.quit(); onSaveFailed: Qt.quit() }
    function done(paths) { out.setText(JSON.stringify({ paths: paths, filter: filters.length ? filter : -1 })); }
    function cancel() { Qt.quit(); }
    function accept() {
        const one = app.sel.one;
        if (mode === "folder") return done([one && one.isDir ? one.path : app.dir]);
        if (mode === "open") {
            if (chosen.length) return done((many ? chosen : chosen.slice(0, 1)).map(e => e.path));
            return one && one.isDir ? app.navigate(one.path) : app.say(qsTr("Choose a file"), true);
        }
        const n = name.trim();
        if (!n) { wantsName(); return app.say(qsTr("Enter a name"), true); }
        app.engine.run(["isdir", n, app.dir], r => {
            if (r.ok) { app.navigate(r.path); name = ""; return wantsName(); }
            if (r.file && replacing !== r.path) { replacing = r.path; return app.say(qsTr("\"%1\" already exists. Click again to replace it").arg(Format.baseName(r.path)), true); }
            done([r.path || app.dir + "/" + n]);
        });
    }
    // Enter or double-click on a file
    function take(e) { if (mode === "save") name = e.name; else app.sel.only(e.path); accept(); }
}
