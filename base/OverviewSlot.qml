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
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Ignore
    View { anchors.fill: parent; slot: "overview"; nakar: root.nakar; active: root.visible }
}
