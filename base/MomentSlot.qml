// A moment of the theme on one screen, above everything. The theme draws the first screen; the others are covered with its color.
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    readonly property var moments: nakar.moments
    readonly property bool main: screen === Quickshell.screens[0]
    readonly property bool entering: moments.now === "enter"
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "nakar-moment"
    WlrLayershell.keyboardFocus: main ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    Rectangle {
        id: all
        anchors.fill: parent; color: root.moments.back; focus: true
        opacity: root.entering ? 1 : 0
        // Its first picture is out: now the bar and the dock can come up behind
        Connections { target: all.Window.window; enabled: root.main && root.moments.opening; function onFrameSwapped() { root.moments.opening = false } }
        Component.onCompleted: if (!root.entering) opacity = 1
        Behavior on opacity { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        Keys.onPressed: ev => { ev.accepted = true; if (!ev.isAutoRepeat) root.moments.finish() }
        Loader {
            id: view
            anchors.fill: parent; active: root.main
            Component.onCompleted: if (root.main) setSource(root.moments.view, {nakar: root.nakar, kind: root.moments.now, what: root.moments.what})
            onStatusChanged: if (status === Loader.Error) Qt.callLater(root.moments.failed)
        }
        Connections { target: view.item; ignoreUnknownSignals: true; function onDone() { root.moments.finish() } }
        Binding { when: view.item?.ready !== undefined; target: view.item; property: "ready"; value: root.moments.ready }
        MouseArea { anchors.fill: parent; cursorShape: Qt.BlankCursor; onClicked: root.moments.finish() }
    }
    // Once over, it clears and the desktop is behind. When leaving for real it stays until the end
    Connections {
        target: root.moments
        function onOverChanged() { if (root.moments.over && (root.moments.now !== "leave" || root.moments.trying)) { all.opacity = 0; gone.start() } }
    }
    Timer { id: gone; interval: 300; onTriggered: if (root.main) root.moments.close() }
}
