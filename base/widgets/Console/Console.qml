import QtQuick
import Nakar.Widgets

// One-line commands. `nakar.orders` parses and executes them, same as Nako uses: here you just type them and read the reply.
Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")
    readonly property bool keys: true
    readonly property string examples: qsTr("open gallery · dark mode · volume 40 · remind me…")

    property string response: ""
    property bool failure: false
    property var history: []
    property int historyPosition: -1

    function execute(text) {
        const raw = String(text || "").trim()
        if (!raw) return
        history = [raw].concat(history.filter(x => x !== raw)).slice(0, 20)
        historyPosition = -1
        if (/^(ayuda|help|\?)$/i.test(raw)) { failure = false; response = examples; return }
        nakar.orders.ask(raw, r => {
            failure = !r.ok
            response = r.nothing ? qsTr("Unknown command \"%1\". Type \"help\"").arg(raw) : r.confirms ? qsTr("%1 Type yes or no").arg(r.text) : r.text || qsTr("Done")
        })
    }

    function browseHistory(delta) {
        if (!history.length) return ""
        historyPosition = Math.max(-1, Math.min(history.length - 1, historyPosition + delta))
        return historyPosition >= 0 ? history[historyPosition] : ""
    }
}
