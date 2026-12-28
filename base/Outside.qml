// Everything around what is open. The windows of the bar and the dock end where the theme says, and a click further away went to the program underneath:
// the calendar, the control center or the menu of an app stayed there. This one covers the rest of the screen, only meanwhile, and closes them.
// A view of the dock with something open says so with `keys: true`, and closes it in `dismiss()`.
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    required property var bar
    required property var dock
    readonly property bool panel: nakar.inBar
    readonly property bool menu: !panel && dock.shown?.keys === true && typeof dock.shown.dismiss === "function"
    readonly property rect top: panel ? bar.whole : bar.strip
    readonly property rect low: menu || bar.strip.height === 0 && panel ? dock.whole : dock.strip
    visible: (panel || menu) && !nakar.theme.entry
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "dock"           // so that KWin does not animate it
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    component Hole: Region { required property rect of; intersection: Intersection.Subtract; x: of.x; y: of.y; width: of.width; height: of.height }
    mask: Region { item: all; Hole { of: root.top } Hole { of: root.low } }
    MouseArea {
        id: all
        anchors.fill: parent; acceptedButtons: Qt.AllButtons
        onPressed: if (root.panel) root.nakar.panel = ""; else root.dock.shown.dismiss()
    }
}
