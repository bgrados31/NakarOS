import QtQuick
import Quickshell.Io

// What is remembered across windows, in a file all of them watch. Read: `get(key)`; change: `set(key, value)`.
Item {
    id: prefs
    required property string path
    property var data: ({})
    property string last: ""
    property var defaults: ({})                  // default value for each until changed
    function get(k) { return data[k] !== undefined ? data[k] : defaults[k]; }
    function set(k, v) {
        const d = Object.assign({}, data); d[k] = v; data = d;
        last = JSON.stringify(d);
        file.setText(last);
    }
    // each folder remembers its sort order and view
    function folder(dir, k) { const f = (get("folders") || {})[dir]; return f && f[k] !== undefined ? f[k] : undefined; }
    function setFolder(dir, k, v) {
        const all = Object.assign({}, get("folders")), f = Object.assign({}, all[dir]);
        f[k] = v; delete all[dir]; all[dir] = f;           // last touched, at the end
        const keys = Object.keys(all);
        keys.slice(0, Math.max(0, keys.length - 200)).forEach(p => delete all[p]);
        set("folders", all);
    }
    FileView {
        id: file
        path: prefs.path
        blockLoading: true; atomicWrites: true; watchChanges: true; printErrors: false
        onFileChanged: reload()
        onLoaded: { const t = text(); if (t === prefs.last) return; try { prefs.data = JSON.parse(t); prefs.last = t; } catch (e) {} }
        onLoadFailed: err => { if (err === FileViewError.FileNotFound) setText("{}"); }
    }
}
