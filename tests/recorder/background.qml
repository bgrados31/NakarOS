// Known colors to look for in the video, and a badge that must not be in it.
import QtQuick
import Quickshell
import Quickshell.Wayland

ShellRoot {
PanelWindow {
    margins.top: 64
    WlrLayershell.layer: WlrLayer.Top
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; left: true }
    implicitWidth: 60; implicitHeight: 47
    color: "#ff00ff"
}
// the controls of a theme, somewhere else
PanelWindow {
    margins.top: 120
    WlrLayershell.layer: WlrLayer.Top
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; left: true }
    implicitWidth: 60; implicitHeight: 20
    color: "#ff00ff"
}
PanelWindow {
    anchors { top: true; bottom: true; left: true; right: true }
    WlrLayershell.layer: WlrLayer.Background
    exclusionMode: ExclusionMode.Ignore
    color: "#193467"
    Rectangle { x: 100; y: 100; width: 300; height: 200; color: "#fd7021" }
    Rectangle { x: 100; y: 100; width: 80; height: 60; color: "#00dd96" }
}
}
