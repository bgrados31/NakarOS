import QtQuick
import Nakar.Parts

// App sections, in a row: { id, label, icon }. A drop highlights the active one and travels when switching.
// `compact` leaves only icons (and the active item's label); with `mini`, not even that.
Item {
    id: seg
    property var options: []
    property string current: ""
    property bool compact: false
    property bool mini: false
    property real pad: 14
    property bool even: false            // all equal width: numbers, sizes, yes or no
    readonly property real widest: { let w = height; for (let i = 0; i < reps.count; i++) { const it = reps.itemAt(i); if (it) w = Math.max(w, it.own); } return w; }
    readonly property real natural: row.implicitWidth
    signal picked(string id)
    implicitWidth: row.implicitWidth; implicitHeight: 36
    readonly property Item sel: { void row.children.length; void compact; for (let i = 0; i < reps.count; i++) { const it = reps.itemAt(i); if (it && it.modelData.id === current) return it; } return null; }
    // angular: tabs over a line, the chosen one underlined; the even ones, boxes
    Rectangle { visible: Theme.angular; anchors.fill: parent; color: seg.even ? Theme.creamA(0.04) : "transparent"; border { width: seg.even ? 1 : 0; color: Theme.creamA(0.14) } }
    Rectangle { visible: Theme.angular && !seg.even; anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.12) }
    Drop { anchors.fill: parent; color: Theme.angular ? Theme.fade(Theme.red, seg.even ? 0.24 : 0.1) : Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18); from: seg.sel ? seg.sel.x : 0; to: seg.sel ? seg.sel.x + seg.sel.width : 0 }
    Row {
        id: row
        height: parent.height
        Repeater {
            id: reps
            model: seg.options
            Item {
                id: opt
                required property var modelData
                readonly property bool on: modelData.id === seg.current
                readonly property color tone: Theme.angular ? (on ? Theme.white : mouse.containsMouse ? Theme.cream : Theme.muted) : on ? Theme.accentText : Theme.cream
                readonly property bool worded: !!modelData.label && (!modelData.icon || (seg.compact ? on && !seg.mini : true))
                readonly property real own: inner.implicitWidth + 2 * seg.pad
                width: seg.even ? Math.max(own, seg.widest) : own; height: row.height
                Accessible.role: Accessible.PageTab; Accessible.name: modelData.label || ""
                Rectangle { anchors.fill: parent; radius: Theme.r(height / 2); color: Theme.creamA(mouse.containsMouse && !opt.on ? 0.07 : 0); Behavior on color { ColorAnimation { duration: 120 } } }
                Row {
                    id: inner
                    anchors.centerIn: parent; spacing: 8
                    VIcon { visible: !!opt.modelData.icon; anchors.verticalCenter: parent.verticalCenter; name: opt.modelData.icon || "file"; size: Theme.angular ? 16 : 19; color: opt.tone }
                    Say { visible: opt.worded; anchors.verticalCenter: parent.verticalCenter; text: Theme.angular ? (opt.modelData.label || "").toUpperCase() : opt.modelData.label || ""; size: Theme.angular ? 12 : 14; font.letterSpacing: Theme.angular ? 1.3 : 0; strong: Theme.angular ? 700 : opt.on ? 660 : 520; color: opt.tone }
                }
                MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: seg.picked(opt.modelData.id) }
                Tip { shown: mouse.containsMouse && !opt.worded; text: opt.modelData.label || "" }
            }
        }
    }
}
