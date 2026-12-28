// Desktop menu: right-click on the wallpaper.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Parts

PanelWindow {
    id: root
    required property var nakar
    property bool open: false
    property string widget: ""                 // the widget it was opened on
    function openWidget(use, x, y) {
        const w = nakar.widgets.find(use)
        widget = use; open = true
        menu.openAt(x, y, [
            {label: qsTr("Move and adjust"), icon: "sliders", act: "w:adjust"},
            {label: qsTr("Above windows"), icon: "up", on: w?.above === true, act: "w:atop"},
            {label: qsTr("All widgets"), icon: "grid", act: "w:all"}, {sep: true},
            {label: qsTr("Hide"), icon: "eye", act: "w:hide"}])
        menu.forceActiveFocus()
    }
    function openAt(x, y) {
        const n = nakar, dark = n.mode.dark
        open = true
        menu.openAt(x, y, [
            {label: qsTr("Change wallpaper"), icon: "image", act: "background"},
            {label: dark ? qsTr("Light mode") : qsTr("Dark mode"), icon: dark ? "sun" : "moon", act: "mode"},
            {label: qsTr("Widgets"), icon: "grid", act: "w:all"},
            {label: qsTr("Display & brightness"), icon: "desktop", act: "screen"}, {sep: true},
            {label: qsTr("Capture"), icon: "shot", act: "capture"},
            {label: qsTr("Open home folder"), icon: "folder", act: "house"},
            {label: qsTr("Open terminal"), icon: "terminal", act: "terminal"},
            {label: qsTr("Activity"), icon: "speed", act: "activity"}, {sep: true},
            {label: qsTr("Settings"), icon: "gear", act: "settings"}])
        menu.forceActiveFocus()
    }
    visible: open
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    Menu {
        id: menu
        onVisibleChanged: if (!visible) root.open = false
        Keys.onPressed: e => { if (e.key === Qt.Key_Down) step(1); else if (e.key === Qt.Key_Up) step(-1); else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) activate(); else if (e.key === Qt.Key_Escape) close(); e.accepted = true }
        onPicked: act => {
            const n = root.nakar
            if (act === "w:adjust") n.widgets.edit(root.widget)
            else if (act === "w:all") n.widgets.edit("")
            else if (act === "w:atop") n.widgets.put(root.widget, {above: n.widgets.find(root.widget)?.above !== true})
            else if (act === "w:hide") n.widgets.put(root.widget, {enabled: false})
            else if (act === "mode") n.mode.toggle()
            else if (act === "screen") n.show("control", "screen")
            else if (act === "house") Quickshell.execDetached(["xdg-open", Quickshell.env("HOME")])
            else if (act === "terminal") Quickshell.execDetached([n.bin, "terminal"])
            else if (act === "activity") n.launch("activity")
            else if (act === "settings") n.launch("settings")
            else n.show(act)
        }
    }
}
