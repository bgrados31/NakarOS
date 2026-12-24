import QtQuick
import Nakar.Parts
import Quickshell.Io

// What was copied or cut. Goes to the system clipboard for pasting in other apps, and to a file watched by all
// windows so cutting in one and pasting in another also moves.
Item {
    id: clip
    required property string path
    property string mode: ""              // "copy", "cut", or ""
    property var paths: []
    property string last: ""
    readonly property var held: { const m = {}; paths.forEach(p => m[p] = true); return m; }
    function isCut(p) { return mode === "cut" && held[p] === true; }

    function put(m, list) {
        mode = m; paths = list;
        last = JSON.stringify({ mode: m, paths: list });
        file.setText(last);
        if (list.length) copier.paths(list);
    }
    Copier { id: copier }
    function clear() { put("", []); }
    // cb(mode, paths): ours if still in the clipboard; otherwise, whatever another program put there.
    // "image" with no paths: there is a loose image (a screenshot, something copied from a page)
    function read(cb) {
        if (reader.running) return;
        reader.cb = cb;
        reader.running = true;
    }
    Process {
        id: reader
        property var cb: null
        command: ["sh", "-c", 't=$(wl-paste -l 2>/dev/null) || t=; case "$t" in *text/uri-list*) case "$t" in *application/x-kde-cutselection*) '
            + '[ "$(wl-paste -n -t application/x-kde-cutselection)" = 1 ] && echo cut || echo copy;; *) echo copy;; esac; exec wl-paste -n -t text/uri-list;; '
            + '*image/png*) echo image;; *) echo none;; esac']
        stdout: StdioCollector {
            onStreamFinished: {
                const lines = text.split(/\r?\n/), kind = lines.shift();
                const found = lines.filter(l => l.startsWith("file://")).map(Format.fromUrl);
                const ours = clip.paths.length && (kind === "none" || found.join("\n") === clip.paths.join("\n"));
                if (ours) reader.cb(clip.mode, clip.paths);
                else reader.cb(found.length ? kind : kind === "image" ? "image" : "", found);
            }
        }
    }
    FileView {
        id: file
        path: clip.path
        atomicWrites: true; watchChanges: true; printErrors: false
        onFileChanged: reload()
        onLoaded: { const t = text(); if (t === clip.last) return; try { const d = JSON.parse(t); clip.last = t; clip.mode = d.mode; clip.paths = d.paths; } catch (e) {} }
        onLoadFailed: err => { if (err === FileViewError.FileNotFound) setText('{"mode":"","paths":[]}'); }
    }
}
