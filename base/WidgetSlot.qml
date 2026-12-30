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
    // A theme with `design` places them in pixels of its drawing, and they grow with the screen
    readonly property real scaling: nakar.theme.scaling(screen)
    function px(n) { return Math.round(n * scaling) }
    color: "transparent"
    visible: loader.status !== Loader.Error && loader.source != "" && !nakar.moments.waiting
    implicitWidth: Math.ceil(place.width * scaling)
    implicitHeight: Math.ceil(place.height * scaling)
    // a widget with gaps says where it takes clicks (`hit`); the rest is for the wallpaper
    mask: !nakar.widgets.editing && loader.item?.hit ? loader.item.hit : null
    exclusiveZone: 0
    // while placing them, above windows so they are visible
    WlrLayershell.layer: place.above || nakar.widgets.editing ? WlrLayer.Top : WlrLayer.Bottom
    WlrLayershell.keyboardFocus: loader.item?.keys === true ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    anchors { left: root.hx !== "right"; right: root.hx === "right"; top: root.hy !== "bottom"; bottom: root.hy === "bottom" }
    margins {
        left: root.hx === "center" ? Math.round((root.free.width - root.width) / 2) + root.px(root.place.dx ?? 0) : root.px(root.edge + (root.place.dx ?? 0))
        // what is drawn starts at its top left corner: that is the one laid on whole pixels, whatever edge it hangs from
        right: root.px(root.edge + (root.place.dx ?? 0) + root.place.width) - root.width
        top: root.hy === "center" ? Math.round((root.free.height - root.height) / 2) + root.px(root.place.dy ?? 0) : root.px(root.edge + (root.place.dy ?? 0))
        bottom: root.px(root.edge + (root.place.dy ?? 0) + root.place.height) - root.height
    }
    required property rect free                 // area left free by the bar and the dock
    // where its top left corner is on the screen, for the widget that opens something beside itself
    readonly property point corner: Qt.point(free.x + (hx === "right" ? free.width - width - margins.right : margins.left), free.y + (hy === "bottom" ? free.height - height - margins.bottom : margins.top))
    onCornerChanged: loader.dress()
    // under the widget, which may have its own use for the right button
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.RightButton; onPressed: m => root.menu(root.use, m.x, m.y) }
    Loader {
        id: loader
        width: root.place.width; height: root.place.height
        transform: Scale { xScale: root.scaling; yScale: root.scaling }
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
        function dress() { if (item) { item.options = now.options ?? {}; if ("place" in item) item.place = now; if ("corner" in item) item.corner = root.corner } }
    }
}
