import QtQuick
import Quickshell
import Quickshell.Io

// Themes and their widgets, as reported by `nakar desktop widgets`. Each change returns the full list, so what is shown is what is saved.
QtObject {
    id: store
    required property var app
    property bool ready: false
    property var catalog: []                 // all available widgets: {use, name, description, icon, width, height, options, preview, global, owner, ownerName}
    property var themes: []                  // {id, name, path, active, widgets: [{use, enabled, fromTheme, changed, missing, x, y, dx, dy, …}]}

    function theme(id) { return themes.find(t => t.id === id) || null; }
    function info(use) { return catalog.find(w => w.use === use) || null; }
    function placed(id, use) { const t = theme(id); return t ? t.widgets.find(w => w.use === use && !w.missing) || null : null; }
    function on(id, use) { const w = placed(id, use); return !!w && w.enabled; }
    function count(id) { const t = theme(id); return t ? t.widgets.filter(w => w.enabled && !w.missing).length : 0; }

    function reload() { run(["list"]); }
    function put(id, use, changes) { run(["put", id, use, JSON.stringify(changes)]); }
    function remove(id, use) { run(["remove", id, use]); }
    function restore(id) { run(["restore", id]); }
    function place() { Quickshell.execDetached(app.nakar("desktop", "place-widgets")); }

    property var _queue: []
    property string _seen: ""
    function run(args) {
        if (args[0] === "list" && _queue.some(a => a[0] === "list")) return;
        _queue.push(args);
        next();
    }
    function next() {
        if (proc.running || !_queue.length) return;
        proc.command = app.nakar("desktop", "widgets", ..._queue.shift());
        proc.running = true;
    }
    property Process proc: Process {
        property string said: ""
        stdout: StdioCollector { onStreamFinished: store.take(text) }
        stderr: StdioCollector { onStreamFinished: store.proc.said = text.trim() }
        onExited: code => {
            if (code !== 0) store.app.toast.show(said || qsTr("Couldn't save the change"), true);
            Qt.callLater(() => store.next());
        }
    }
    function take(text) {
        if (!text.trim()) return;
        let d;
        try { d = JSON.parse(text); } catch (e) { return; }
        const cat = JSON.stringify(d.catalog);
        if (cat !== _seen) { _seen = cat; catalog = d.catalog; }        // the same list does not redraw the options
        themes = d.themes;
        ready = true;
        if (!saved.loaded) saved.reload();                              // the first time the file did not exist and could not be watched
    }

    // Changes moved on the desktop itself appear here immediately
    property FileView saved: FileView {
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/widgets.json"
        printErrors: false; watchChanges: true
        onFileChanged: { reload(); store.reload(); }
    }
}
