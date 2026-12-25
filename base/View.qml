// Loads the theme view and falls back to the neutral one if it fails to compile.
import QtQuick

Loader {
    id: root
    required property string slot
    required property var nakar
    readonly property url wanted: nakar.theme.settled ? nakar.theme.view(slot) : ""
    onWantedChanged: load()
    Component.onCompleted: load()
    property url current
    function load() {
        if (current === wanted) return
        current = wanted
        if (wanted == "") source = ""; else setSource(wanted, {nakar: nakar})
    }
    onStatusChanged: if (status === Loader.Error) Qt.callLater(nakar.theme.viewFailed, slot)
}
