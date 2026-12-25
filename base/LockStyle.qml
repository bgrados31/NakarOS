// How the person wants the lock screen: `lock.json`, written by `nakar desktop gallery lock`. Without it, or with a value that makes no
// sense, it is the classic one.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var theme
    property var raw: ({})
    // The theme's own drawing of this screen, unless the person chose one of the other lock screens
    readonly property var drawn: theme.raw.lock?.view && (!raw.id || String(raw.id).startsWith("theme:")) ? theme.raw.lock : null
    readonly property string view: drawn ? theme.source + "/" + drawn.view : ""
    readonly property string choice: {
        const all = (drawn?.choices ?? []).map(c => c.id), mine = String(raw.id ?? "").slice(6)
        return all.includes(mine) ? mine : all[0] ?? ""
    }
    // What that drawing says, in the person's language: the texts of the theme with the note `lock`
    readonly property string words: {
        const out = {}
        if (drawn) for (const said in theme.words) if (theme.words[said]?.lock) out[said] = theme.words[said].lock
        return JSON.stringify(out)
    }
    readonly property var clock: raw.clock && typeof raw.clock === "object" ? raw.clock : ({})
    readonly property string place: ["center", "top", "left", "corner"].includes(clock.place) ? clock.place : "center"
    readonly property real size: within(clock.size, 0.6, 1.8, 1)
    readonly property bool stack: clock.stack === true
    readonly property bool accent: clock.color === "accent"
    readonly property real veil: within(raw.veil, 0, 0.8, -1)       // -1: whatever suits the mode
    readonly property bool bare: raw.card === "bare"
    function within(v, a, b, other) { return typeof v === "number" && v >= a && v <= b ? v : other }
    function photo(night) { const f = String(night && raw.night || raw.day || ""); return f.startsWith("/") ? "file://" + f.split("/").map(encodeURIComponent).join("/") : "" }

    readonly property string dir: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar"
    // Only an existing file can be watched: create it empty before reading if missing.
    Process {
        running: true
        command: ["sh", "-c", 'mkdir -p "$1" && { [ -s "$1/lock.json" ] || echo "{}" >"$1/lock.json"; }', "sh", root.dir]
        onExited: record.path = root.dir + "/lock.json"
    }
    FileView {
        id: record
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { const v = JSON.parse(text()); root.raw = v && typeof v === "object" ? v : {} } catch (e) { root.raw = {} } }
        onLoadFailed: root.raw = {}
    }
}
