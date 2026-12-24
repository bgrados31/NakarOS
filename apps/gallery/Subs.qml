import QtQuick
import Qt.labs.folderlistmodel
import Quickshell.Io
import Nakar.Parts

// Video subtitles: embedded tracks (rendered by the player) and sidecar `.srt` or `.vtt` files with the same
// name (rendered by the face via `line`). `options` is the menu list; choose(id) selects: "" none, "inside:N", or path.
Item {
    id: subs
    property string path: ""             // the video; empty means none
    property var player
    property string chosen: ""
    property var cues: []                // [{from, to, text}] from the selected file, sorted
    readonly property string base: Format.baseName(path).replace(/\.\w+$/, "")
    readonly property var files: {
        const out = [];
        if (path && beside.status === FolderListModel.Ready) for (let i = 0; i < beside.count; i++) { const n = beside.get(i, "fileName"); if (n.startsWith(base)) out.push({ path: beside.get(i, "filePath"), name: n.slice(base.length + 1).replace(/\.?(srt|vtt)$/i, "") }); }
        return out;
    }
    readonly property var inside: player ? player.subtitleTracks : []
    readonly property var options: [{ id: "", label: qsTr("No subtitles") }]
        .concat(files.map(f => ({ id: f.path, label: f.name ? language(f.name) : qsTr("Next to the video") })))
        .concat(inside.map((t, i) => ({ id: "inside:" + i, label: trackName(t, i) })))
    // the active cue
    readonly property string line: {
        if (!cues.length || !player) return "";
        const ms = player.position;
        let a = 0, b = cues.length - 1;
        while (a < b) { const m = (a + b + 1) >> 1; if (cues[m].from <= ms) a = m; else b = m - 1; }
        return cues[a].from <= ms && ms < cues[a].to ? cues[a].text : "";
    }
    function language(code) {
        const l = Qt.locale(code.replace("-", "_"));
        const known = /^[a-z]{2,3}([-_][A-Za-z]{2,4})?$/.test(code) && l.name !== "C" ? l.nativeLanguageName.replace(/ (de|of) .*/, "") : "";
        return known ? known[0].toUpperCase() + known.slice(1) : code;
    }
    function trackName(t, i) {
        const title = t.stringValue(0), lang = t.stringValue(6);     // MediaMetaData.Title and Language
        return title || lang || qsTr("Track %1").arg(i + 1);
    }
    function choose(id) {
        chosen = id;
        cues = [];
        if (player) player.activeSubtitleTrack = id.startsWith("inside:") ? Number(id.slice(7)) : -1;
        reader.path = id.startsWith("/") ? id : "";
    }
    // sidecar subtitles load automatically: whoever put them there wants them
    onPathChanged: choose("")
    onFilesChanged: if (!chosen && files.length) choose((files.find(f => f.name === Qt.locale().name.slice(0, 2)) || files[0]).path)
    function read(raw) {
        const ms = t => { const p = t.replace(",", ".").split(":").map(Number); return Math.round(((p.length > 2 ? p[p.length - 3] * 3600 : 0) + p[p.length - 2] * 60 + p[p.length - 1]) * 1000); };
        const out = [];
        for (const block of raw.replace(/\r/g, "").replace(/^\ufeff/, "").split(/\n\s*\n/)) {
            const m = block.match(/((?:\d+:)?\d+:\d+[.,]\d+)\s*-->\s*((?:\d+:)?\d+:\d+[.,]\d+)[^\n]*\n([\s\S]+)/);
            if (m) out.push({ from: ms(m[1]), to: ms(m[2]), text: m[3].replace(/<[^>]*>|\{\\[^}]*\}/g, "").trim() });
        }
        cues = out.sort((a, b) => a.from - b.from);
    }
    FolderListModel {
        id: beside
        folder: Format.url(subs.path ? Format.dirName(subs.path) : "/nonexistent-nakar")
        showDirs: false; caseSensitive: false; nameFilters: ["*.srt", "*.vtt"]
    }
    FileView {
        id: reader
        printErrors: false
        // many older files are not UTF-8: if garbled characters appear, fall back to Windows encoding
        onLoaded: {
            let t = text();
            if (t.includes("\ufffd")) { t = ""; for (const b of new Uint8Array(data())) t += String.fromCharCode(b); }
            subs.read(t);
        }
    }
}
