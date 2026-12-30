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
    // A view with `curtain` covers and uncovers by itself: it says when nothing is seen behind (`covered`) and is told when to open (`closing`)
    readonly property bool curtain: view.item?.curtain === true
    // How long it takes to clear: the view can say so
    readonly property int fade: Math.max(0, Math.min(1000, view.item?.fade ?? 260))
    color: root.curtain ? "transparent" : root.moments.back
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "nakar-moment"
    WlrLayershell.keyboardFocus: main ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    Rectangle {
        id: all
        anchors.fill: parent; color: root.curtain ? "transparent" : root.moments.back; focus: true
        opacity: root.entering ? 1 : 0
        // Its first picture is out: now the bar and the dock can come up behind
        Connections { target: all.Window.window; enabled: root.main && root.moments.opening; function onFrameSwapped() { root.moments.opening = false } }
        Component.onCompleted: if (!root.entering) opacity = 1
        Behavior on opacity { enabled: !root.curtain; NumberAnimation { duration: root.moments.over ? root.fade : 260; easing.type: root.fade > 400 ? Easing.InOutQuad : Easing.OutCubic } }
        Keys.onPressed: ev => { ev.accepted = true; if (!ev.isAutoRepeat) root.moments.finish() }
        Loader {
            id: view
            anchors.fill: parent; active: root.main
            Component.onCompleted: if (root.main) setSource(root.moments.view, {nakar: root.nakar, kind: root.moments.now, what: root.moments.what})
            onStatusChanged: if (status === Loader.Error) Qt.callLater(root.moments.failed)
        }
        Connections { target: view.item; ignoreUnknownSignals: true; function onDone() { root.moments.finish() } }
        Binding { when: view.item?.ready !== undefined; target: view.item; property: "ready"; value: root.moments.ready }
        Binding { when: root.curtain; target: view.item; property: "closing"; value: root.moments.over && (root.moments.now !== "leave" || root.moments.trying) }
        Binding { when: root.main; target: root.moments; property: "curtained"; value: root.curtain; restoreMode: Binding.RestoreNone }
        Connections { target: root.curtain ? view.item : null; ignoreUnknownSignals: true; function onCoveredChanged() { if (view.item.covered && root.moments.theme.held) root.moments.theme.release() } }
        MouseArea { anchors.fill: parent; cursorShape: Qt.BlankCursor; onClicked: root.moments.finish() }
    }
    // Once over, it clears and the desktop is behind. When leaving for real it stays until the end
    Connections {
        target: root.moments
        function onOverChanged() { if (root.moments.over && (root.moments.now !== "leave" || root.moments.trying)) { if (!root.curtain) all.opacity = 0; gone.start() } }
    }
    Connections {
        target: root.moments; enabled: root.main
        function onPhoto() {
            const v = view.item, done = v && v.width > 0 && v.grabToImage(p => root.moments.taken(p.saveToFile(root.moments.picture)), Qt.size(Math.round(v.width * 1080 / v.height), 1080))
            if (!done) root.moments.taken(false)
        }
    }
    Timer { id: gone; interval: root.fade + 40; onTriggered: if (root.main) root.moments.close() }
}
