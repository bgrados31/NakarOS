// The screensaver of the theme on one screen, above everything. Any key, press or movement takes it away.
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    readonly property bool main: screen === Quickshell.screens[0]
    color: "black"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "nakar-moment"
    WlrLayershell.keyboardFocus: main ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    Loader {
        id: view
        anchors.fill: parent
        Component.onCompleted: setSource(root.nakar.saver.view, {nakar: root.nakar, main: root.main})
        onStatusChanged: if (status === Loader.Error) Qt.callLater(root.nakar.saver.failed)
    }
    MouseArea {
        property var at: null
        anchors.fill: parent; focus: true; hoverEnabled: true; acceptedButtons: Qt.AllButtons; cursorShape: Qt.BlankCursor
        onPressed: root.nakar.saver.stop()
        onWheel: root.nakar.saver.stop()
        // the first place is where the pointer already was
        onPositionChanged: e => { if (!at) at = Qt.point(e.x, e.y); else if (Math.hypot(e.x - at.x, e.y - at.y) > 6) root.nakar.saver.stop() }
        Keys.onPressed: e => { e.accepted = true; root.nakar.saver.stop() }
    }
}
