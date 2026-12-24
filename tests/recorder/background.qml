import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    anchors { top: true; bottom: true; left: true; right: true }
    WlrLayershell.layer: WlrLayer.Background
    exclusionMode: ExclusionMode.Ignore
    color: "#193467"
    Rectangle { x: 100; y: 100; width: 300; height: 200; color: "#fd7021" }
    Rectangle { x: 100; y: 100; width: 80; height: 60; color: "#00dd96" }
}
