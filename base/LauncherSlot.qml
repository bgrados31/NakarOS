import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    visible: nakar.launcherOpen
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    WlrLayershell.layer: nakar.tour.active ? WlrLayer.Top : WlrLayer.Overlay      // during the intro, Nako is on top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Normal
    MouseArea { anchors.fill: parent; onClicked: root.nakar.launcherOpen = false }
    Shortcut { sequence: "Escape"; enabled: root.visible; onActivated: root.nakar.launcherOpen = false }
    View { id: view; anchors.fill: parent; slot: "launcher"; nakar: root.nakar; active: root.visible }
    function zone(what) { const it = view.item?.places?.[what]; if (!it) return Qt.rect(0, 0, 0, 0); const p = it.mapToItem(null, 0, 0); return Qt.rect(p.x + taken("left"), p.y + taken("top"), it.width, it.height) }
    function taken(edge) { return [nakar.tour.slots.bar, nakar.tour.slots.dock].reduce((n, s) => n + (s?.visible && s.effectiveEdge === edge ? s.exclusiveZone : 0), 0) }       // this window starts where the bar and dock end
    Component.onCompleted: nakar.tour.slots.launcher = root
}
