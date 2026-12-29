// Graphics quality chosen by `nakar machine` based on the GPU, or the user's preference in Settings (`level`).
import QtQuick
import Quickshell
import Quickshell.Io

QtObject {
    id: root
    property var prefs: null
    readonly property var levels: ["complete", "balanced", "light"]
    readonly property string forced: Quickshell.env("NAKAR_LEVEL") ?? ""
    property var data: ({})
    readonly property string preferred: prefs && levels.includes(prefs.level) ? prefs.level : ""
    readonly property string quality: levels.includes(forced) ? forced : preferred ? preferred : levels.includes(data.level) ? data.level : "balanced"
    readonly property bool lightChosen: (forced || preferred) === "light"      // asked for, not guessed from the computer
    // Two cards, and the desktop on the one that uses less: a program can ask for the other
    readonly property bool spare: !!data.gpus && !!data.games && data.gpus.some(g => g.family === "integrated") && data.gpus.some(g => g.node === data.games && g.family === "dedicated")
    onPreferredChanged: if (!preferred) probe.running = true     // back to automatic: check it again
    // Apps follow the desktop: they read the active level here
    readonly property string settled: levels.includes(forced) || preferred || data.level ? quality : ""
    readonly property FileView now: FileView {
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/level-now"
        printErrors: false; blockLoading: true
        readonly property string wanted: root.settled
        onWantedChanged: if (wanted && text().trim() !== wanted) setText(wanted + "\n")
    }
    readonly property Process probe: Process {
        running: true
        command: [Quickshell.env("NAKAR_BIN") || "nakar", "machine"]
        stdout: StdioCollector { onStreamFinished: { try { root.data = JSON.parse(text) } catch (e) {} } }
    }
}
