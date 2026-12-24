import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Widgets

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")
    readonly property bool keys: true

    readonly property bool big: options.big === true
    readonly property string tone: options.color === "soft" || options.color === "accent" ? options.color : "paper"
    property string body: ""
    property bool loaded: false
    property string lastSaved: ""
    property string pending: ""
    readonly property string path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/notes.json"

    function writeOut(fresh) {
        if (fresh === body) return
        body = fresh
        delay.restart()
    }

    function clean() {
        writeOut("")
    }

    function saveNow() {
        delay.stop()
        const payload = JSON.stringify({text: body}) + "\n"
        if (payload === lastSaved && !saver.running) return
        pending = payload
        if (!saver.running) dump()
    }

    function dump() {
        if (!pending || pending === lastSaved) {
            pending = ""
            return
        }
        saver.ongoing = pending
        pending = ""
        saver.command = ["sh", "-c", 'd=$(dirname "$1"); mkdir -p "$d"; tmp="$1.tmp.$$"; cat >"$tmp" && mv -f "$tmp" "$1"', "sh", root.path] // untranslated
        saver.running = true
    }

    Timer {
        id: delay
        interval: 300
        repeat: false
        onTriggered: root.saveNow()
    }

    Process {
        id: saver
        property string ongoing: ""
        stdinEnabled: true
        onStarted: {
            write(ongoing)
            stdinEnabled = false
        }
        onExited: code => {
            stdinEnabled = true
            if (code === 0) root.lastSaved = ongoing
            ongoing = ""
            if (root.pending && root.pending !== root.lastSaved) Qt.callLater(root.dump)
        }
    }

    FileView {
        id: file
        path: root.path
        printErrors: false
        watchChanges: true
        blockLoading: true
        onFileChanged: reload()
        onLoaded: {
            const raw = text()
            if (raw === root.lastSaved) { root.loaded = true; return }
            try {
                const d = JSON.parse(raw || "{}")
                if (typeof d === "string") root.body = d
                else if (d && typeof d.text === "string") root.body = d.text
            } catch (e) {}
            root.lastSaved = JSON.stringify({text: root.body}) + "\n"
            root.loaded = true
        }
        onLoadFailed: root.loaded = true
    }
}
