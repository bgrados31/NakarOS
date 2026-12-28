// Bar or dock: the base decides the window and the theme its edge and size, respecting Settings preferences when the theme allows them.
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property string name
    required property var nakar
    readonly property var drawn: nakar.theme.layout(name)
    readonly property real scaling: nakar.theme.scaling(screen)
    readonly property var basePlace: scaling === 1 ? drawn : Object.assign({}, drawn, {size: Math.ceil(drawn.size * scaling), reach: Math.ceil((drawn.reach ?? 0) * scaling)})
    readonly property var prefSlot: name === "bar" ? nakar.prefs.bar : name === "dock" ? nakar.prefs.dock : null
    readonly property bool usePrefs: nakar.prefs.hasDesktopPrefs && prefSlot !== null
    readonly property bool prefVisible: usePrefs && nakar.theme.supportsPref(name + ".visible") ? prefSlot.visible : true
    readonly property string effectiveEdge: usePrefs && nakar.theme.supportsPref(name + ".edge") ? prefSlot.edge : basePlace.edge
    readonly property int effectiveSize: usePrefs && nakar.theme.supportsPref(name + ".size") ? prefSlot.size : basePlace.size
    readonly property bool autoHide: usePrefs && nakar.theme.supportsPref(name + ".autoHide") ? prefSlot.autoHide : false

    readonly property var place: ({ edge: effectiveEdge, size: effectiveSize, reach: basePlace.reach ?? 0 })
    readonly property bool upright: effectiveEdge === "left" || effectiveEdge === "right"
    visible: prefVisible && effectiveSize > 0 && !nakar.theme.entry && nakar.theme.begun && !nakar.moments.waiting
    // Where each item of the view sits (`places`: {name: item}), on screen. Without that name, the whole strip
    function zone(what) {
        const it = view.item?.places?.[what], W = screen?.width ?? width, H = screen?.height ?? height
        const dx = effectiveEdge === "right" ? W - width : 0, dy = effectiveEdge === "bottom" ? H - height : 0
        if (it) { const p = it.mapToItem(null, 0, 0); return Qt.rect(p.x + dx, p.y + dy, it.width, it.height) }
        return Qt.rect(effectiveEdge === "right" ? W - effectiveSize : 0, effectiveEdge === "bottom" ? H - effectiveSize : 0, upright ? effectiveSize : W, upright ? H : effectiveSize)
    }
    Component.onCompleted: if (screen === Quickshell.screens[0]) nakar.tour.slots[name] = root
    color: "transparent"
    anchors {
        top: root.upright || root.effectiveEdge === "top"
        bottom: root.upright || root.effectiveEdge === "bottom"
        left: !root.upright || root.effectiveEdge === "left"
        right: !root.upright || root.effectiveEdge === "right"
    }
    // "reach" lets the view expand over windows. If the view declares "hit", only that area receives clicks.
    readonly property int reach: place.reach
    implicitWidth: Math.min(effectiveSize + reach, screen?.width ?? 9999)
    implicitHeight: Math.min(effectiveSize + reach, screen?.height ?? 9999)

    // For whoever has to leave it out (Outside.qml): the whole window, or only the strip it occupies when nothing is open
    readonly property rect whole: at(upright ? implicitWidth : implicitHeight)
    readonly property rect strip: at(effectiveSize)
    function at(deep) {
        const W = screen?.width ?? width, H = screen?.height ?? height
        if (!visible) return Qt.rect(0, 0, 0, 0)
        return Qt.rect(effectiveEdge === "right" ? W - deep : 0, effectiveEdge === "bottom" ? H - deep : 0, upright ? deep : W, upright ? H : deep)
    }
    readonly property Item shown: view.item      // the view, once loaded

    property bool revealed: false
    readonly property bool keepShown: !autoHide || revealed || (name === "bar" && (nakar.panelOpen || nakar.notices.fresh.length > 0)) || (name === "dock" && nakar.launcherOpen) || view.item?.busy === true
    Timer { id: hideTimer; interval: 450; onTriggered: root.revealed = false }

    // the view asks for the keys while it has something open to type in: true takes them; "click" lets them go with a click outside
    WlrLayershell.keyboardFocus: view.item?.keys === true || view.item?.keys === "now" ? WlrKeyboardFocus.Exclusive : view.item?.keys === "click" ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    Region { id: edgeMask; item: edgeTrigger }
    mask: autoHide && !keepShown ? edgeMask : (view.item?.hit ?? null)
    exclusiveZone: autoHide ? 0 : effectiveSize

    Item {
        id: edgeTrigger
        visible: root.autoHide
        x: root.effectiveEdge === "right" ? parent.width - 4 : 0
        y: root.effectiveEdge === "bottom" ? parent.height - 4 : 0
        width: root.upright ? 4 : parent.width
        height: root.upright ? parent.height : 4
        HoverHandler {
            onHoveredChanged: {
                if (hovered) { hideTimer.stop(); root.revealed = true }
            }
        }
    }

    View {
        id: view
        anchors.fill: parent
        slot: root.name
        nakar: root.nakar
        active: root.visible
        opacity: root.keepShown ? 1 : 0
        visible: opacity > 0            // hidden, its buttons would still catch the pointer before the edge does
        enabled: root.keepShown
        Behavior on opacity { enabled: root.nakar.prefs.animations && root.nakar.quality !== "light"; NumberAnimation { duration: 160 } }
        HoverHandler {
            enabled: root.autoHide && root.keepShown
            onHoveredChanged: {
                if (hovered) { hideTimer.stop(); root.revealed = true }
                else hideTimer.restart()
            }
        }
    }
    // Pressing here also ends what was open elsewhere; the press goes on to whatever it was for. On top, or the buttons keep it for themselves
    Item {
        anchors.fill: parent
        PointHandler { acceptedButtons: Qt.AllButtons; onActiveChanged: if (active) root.nakar.pressed(root.name, view, point.scenePressPosition) }
    }
}
