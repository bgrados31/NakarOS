// A small terminal for a theme that wants to draw it (panel "terminal", Super+X): one line at a time, what it answers, and the ones before.
// `nakar desktop console` runs them; what needs a whole screen or a password goes to the person's real terminal. Nothing runs until somebody writes.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    readonly property string home: Quickshell.env("HOME")
    property string folder: home
    readonly property string place: folder === home ? "~" : folder.startsWith(home + "/") ? "~" + folder.slice(home.length) : folder
    property var lines: []                                  // {kind, text}: "asked", "said", "wrong" (it ended badly) or "note"
    property var history: []
    readonly property bool busy: engine.running
    signal ended(int code)
    readonly property int most: 800

    function add(kind, text) { const l = lines.concat([{kind: kind, text: text}]); lines = l.length > most ? l.slice(-most) : l }
    // What a command writes comes all at once: it is put together every so often, not line by line
    property var fresh: []
    Timer { id: together; interval: 40; onTriggered: root.pour() }
    function pour() { if (!fresh.length) return; const l = lines.concat(fresh); fresh = []; lines = l.length > most ? l.slice(-most) : l }
    function clear() { fresh = []; lines = [] }

    function run(text) {
        const line = String(text ?? "").trim()
        if (!line) return
        if (history[history.length - 1] !== line) history = history.concat([line]).slice(-200)
        if (line === "clear") return clear()
        add("asked", line)
        if (busy) return add("wrong", qsTr("Something is already running. Ctrl+C stops it"))
        if (line === "exit") { if (nakar.panel === "terminal") nakar.panel = ""; return }
        engine.line = line
        engine.command = [nakar.bin, "desktop", "console", "run", folder, line]; engine.running = true
    }
    function stop() { if (busy) engine.signal(2) }          // again, and it has to
    function open(line) { Quickshell.execDetached([nakar.bin, "terminal", folder].concat(line ? ["--", line] : [])) }
    // done(from, ways): the last word begins at `from` and can be any of `ways`
    function complete(text, done) {
        if (helper.running) return
        helper.done = done; helper.command = [nakar.bin, "desktop", "console", "complete", folder, text]; helper.running = true
    }
    Process {
        id: engine
        property string line: ""
        stdout: SplitParser {
            onRead: text => {
                let r
                try { r = JSON.parse(text) } catch (e) { return }
                if (r.out !== undefined) { root.fresh.push({kind: "said", text: r.out}); if (!together.running) together.start(); return }
                root.pour()
                if (r.needs) { root.add("note", qsTr("This one needs the whole terminal: it opens there")); root.open(engine.line); if (root.nakar.panel === "terminal") root.nakar.panel = ""; return }
                root.folder = r.folder
                if (r.stopped) root.add("wrong", "^C"); else if (r.code) root.add("wrong", qsTr("It ended with code %1").arg(r.code))
                root.ended(r.code)
            }
        }
    }
    Process {
        id: helper
        property var done: null
        stdout: StdioCollector { onStreamFinished: { try { const r = JSON.parse(text); helper.done?.(r.from, r.ways) } catch (e) {} } }
    }
}
