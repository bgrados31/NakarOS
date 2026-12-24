// One window per widget. If it fails to load, only that widget disappears. Right-click to move, configure, or hide it.
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property string use
    required property var nakar
    signal menu(string use, real x, real y)
    readonly property var place: nakar.widgets.find(use) ?? ({use: use, width: 10, height: 10})
    readonly property string hx: place.x ?? "left"
    readonly property string hy: place.y ?? "top"
    readonly property int edge: place.margin ?? 24
    color: "transparent"
    visible: loader.status !== Loader.Error && loader.source != ""
    implicitWidth: place.width
    implicitHeight: place.height
    exclusiveZone: 0
    // while placing them, above windows so they are visible
    WlrLayershell.layer: place.above || nakar.widgets.editing ? WlrLayer.Top : WlrLayer.Bottom
    WlrLayershell.keyboardFocus: loader.item?.keys === true ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    anchors { left: root.hx !== "right"; right: root.hx === "right"; top: root.hy !== "bottom"; bottom: root.hy === "bottom" }
    margins {
        left: root.hx === "center" ? Math.round((root.free.width - root.place.width) / 2) + (root.place.dx ?? 0) : root.edge + (root.place.dx ?? 0)
        right: root.edge + (root.place.dx ?? 0)
        top: root.hy === "center" ? Math.round((root.free.height - root.place.height) / 2) + (root.place.dy ?? 0) : root.edge + (root.place.dy ?? 0)
        bottom: root.edge + (root.place.dy ?? 0)
    }
    required property rect free                 // area left free by the bar and the dock
    Loader {
        id: loader
        anchors.fill: parent
        readonly property int turn: root.nakar.theme.revision
        onTurnChanged: load()
        Component.onCompleted: load()
        function load() {
            const file = root.nakar.widgets.url(root.use)
            if (!file) return tell(false)
            if (source != file) setSource(file, {nakar: root.nakar, options: root.place.options ?? {}})
        }
        onStatusChanged: if (status === Loader.Error || status === Loader.Ready) tell(status === Loader.Ready)
        function tell(ok) { const use = root.use, ws = root.nakar.widgets; Qt.callLater(() => ws.told(use, ok)) }     // one function per widget: callLater merges duplicates
        // options and position update live, without reloading
        readonly property var now: root.place
        onLoaded: dress()
        onNowChanged: dress()
        function dress() { if (item) { item.options = now.options ?? {}; if ("place" in item) item.place = now } }
    }
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.RightButton; onPressed: m => root.menu(root.use, m.x, m.y) }
}
