// Sharing the picture with a projector or a second screen (Super+P): what there is, how it is, and the four ways. `nakar desktop projection` does it;
// KWin keeps what was chosen for each set of screens. Nothing is asked until the panel "project" opens.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    readonly property var modes: ["pc", "mirror", "extend", "second"]
    property string mode: ""                                // the one there is; empty until it is known
    property var main: null                                 // {name, label, on, own}: the computer's; `own`, it is a laptop's
    property var others: []
    property string busy: ""                                // the one being put
    property string error: ""
    readonly property bool alone: mode !== "" && !others.length
    property int index: 0                                   // the one about to be chosen

    readonly property bool shown: nakar.panel === "project" || nakar.aside === "project"
    onShownChanged: if (shown) { error = ""; mode = ""; ask([]) }
    function usable(i) { return i >= 0 && i < modes.length && mode !== "" && (!alone || i === 0) }
    function step(d) {
        if (busy) return
        for (let n = 1; n <= modes.length; n++) { const i = (index + d * n + modes.length * n) % modes.length; if (usable(i)) { index = i; return } }
    }
    function choose(i) {
        if (busy || !usable(i)) return
        index = i
        if (modes[i] === mode) return close()
        busy = modes[i]; error = ""; ask([busy])
    }
    function close() { if (shown) { nakar.panel = ""; nakar.aside = "" } }
    function ask(args) { if (engine.running) return; quiet.restart(); engine.command = [nakar.bin, "desktop", "projection"].concat(args); engine.running = true }
    Process {
        id: engine
        stdout: StdioCollector { id: said }
        stderr: StdioCollector { id: wrong }
        onExited: code => {
            const put = root.busy
            root.busy = ""; quiet.restart()
            if (code !== 0) { root.error = wrong.text.replace(/^nakar: /, "").trim() || qsTr("Couldn't read the screens"); return }
            const s = JSON.parse(said.text)
            root.main = s.main; root.others = s.others; root.mode = s.mode
            if (put) root.close(); else root.index = Math.max(0, root.modes.indexOf(s.mode))
        }
    }

    // One has just been connected: how to choose. Not those that come back because of what was chosen here, nor the ones of the start
    property int many: Quickshell.screens.length
    Timer { id: quiet; interval: 4000; running: true }
    Connections {
        target: Quickshell
        function onScreensChanged() {
            const n = Quickshell.screens.length, more = n > root.many
            root.many = n
            if (!more || quiet.running) return
            root.nakar.notices.raise({id: "projection", app: qsTr("Displays"), appId: "org.nakar.settings", icon: "video-display", title: qsTr("Screen connected"), body: qsTr("Press Super+P to choose how to use it"),
                urgent: false, actions: [{id: "choose", text: qsTr("Choose")}]}, key => { if (key === "choose" || key === "default") root.nakar.show("project") })
        }
    }
}
