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
    Drop { anchors.fill: parent; from: seg.sel ? seg.sel.x : 0; to: seg.sel ? seg.sel.x + seg.sel.width : 0 }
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
                readonly property bool worded: !!modelData.label && (!modelData.icon || (seg.compact ? on && !seg.mini : true))
                readonly property real own: inner.implicitWidth + 2 * seg.pad
                width: seg.even ? Math.max(own, seg.widest) : own; height: row.height
                Accessible.role: Accessible.PageTab; Accessible.name: modelData.label || ""
                Rectangle { anchors.fill: parent; radius: height / 2; color: Theme.creamA(mouse.containsMouse && !opt.on ? 0.07 : 0); Behavior on color { ColorAnimation { duration: 120 } } }
                Row {
                    id: inner
                    anchors.centerIn: parent; spacing: 8
                    VIcon { visible: !!opt.modelData.icon; anchors.verticalCenter: parent.verticalCenter; name: opt.modelData.icon || "file"; size: 19; color: opt.on ? Theme.accentText : Theme.cream }
                    Say { visible: opt.worded; anchors.verticalCenter: parent.verticalCenter; text: opt.modelData.label || ""; strong: opt.on ? 660 : 520; color: opt.on ? Theme.accentText : Theme.cream }
                }
                MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: seg.picked(opt.modelData.id) }
                Tip { shown: mouse.containsMouse && !opt.worded; text: opt.modelData.label || "" }
            }
        }
    }
}
