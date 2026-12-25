// Windows and virtual desktops overview (Meta+Tab).
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    visible: nakar.overviewOpen
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    WlrLayershell.layer: WlrLayer.Overlay
    // Changing desktops, KWin gives the keyboard to a window of the new one: it is asked for again
    WlrLayershell.keyboardFocus: again.running ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive
    Timer { id: again; interval: 60 }
    Connections { target: root.nakar.desktops; function onCurrentChanged() { if (root.visible) again.restart() } }
    exclusionMode: ExclusionMode.Ignore
    View { anchors.fill: parent; slot: "overview"; nakar: root.nakar; active: root.visible }
}
