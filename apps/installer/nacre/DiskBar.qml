// A disk, to scale: who has each piece. With `grip`, the border between Windows and NakarOS can be dragged, or moved with the arrows.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: bar
    property var parts: []               // {name, size, kind: "nakar" | "windows" | "other" | "free" | "data"}
    property int grip: -1                // index of the piece whose left edge moves
    readonly property real total: { let t = 0; for (const p of parts) t += p.size; return t; }
    signal dragged(real at)              // from 0 to 1 across the disk
    signal nudged(int way)
    readonly property real gap: 3
    height: 64
    activeFocusOnTab: grip > 0
    Keys.onLeftPressed: nudged(-1)
    Keys.onRightPressed: nudged(1)
    function tint(kind) { return kind === "nakar" ? Theme.red : kind === "windows" ? "#3d8fc6" : kind === "free" ? Theme.creamA(0.08) : Theme.creamA(kind === "data" ? 0.3 : 0.2); }
    // To scale, but none so thin that it cannot be seen
    readonly property var spots: {
        const room = width - gap * (parts.length - 1), least = 8, thin = p => room * p.size / total < least;
        const rest = parts.filter(p => !thin(p)).reduce((t, p) => t + p.size, 0), free = room - least * parts.filter(thin).length, o = [];
        let x = 0;
        for (const p of parts) { const w = thin(p) ? least : free * p.size / rest; o.push({ x: x, w: w }); x += w + gap; }
        return o;
    }
    Repeater {
        model: bar.parts
        Rectangle {
            required property var modelData
            required property int index
            readonly property var spot: bar.spots[index] || { x: 0, w: 0 }
            readonly property bool roomy: width > 110 && height > 40
            x: spot.x; width: spot.w; height: bar.height
            topLeftRadius: index === 0 ? Math.min(18, height / 2) : Math.min(5, height / 4); bottomLeftRadius: topLeftRadius
            topRightRadius: index === bar.parts.length - 1 ? Math.min(18, height / 2) : Math.min(5, height / 4); bottomRightRadius: topRightRadius
            color: bar.tint(modelData.kind)
            Column {
                visible: parent.roomy; x: 16; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 32
                Say { width: parent.width; size: 14; strong: 660; color: ["nakar", "windows"].includes(modelData.kind) ? modelData.kind === "nakar" ? Theme.redText : "white" : Theme.cream; text: modelData.name }
                Say { width: parent.width; size: 12.5; strong: 560; color: ["nakar", "windows"].includes(modelData.kind) ? modelData.kind === "nakar" ? Theme.redText : "white" : Theme.cream; text: qsTr("%1 GB").arg(Math.round(modelData.size / 1073741824)) }
            }
        }
    }
    Rectangle {
        id: handle
        visible: bar.grip > 0 && bar.grip < bar.spots.length
        x: visible ? bar.spots[bar.grip].x - bar.gap / 2 - width / 2 : 0; anchors.verticalCenter: parent.verticalCenter
        width: 22; height: 44; radius: 11; color: Theme.panel; border { width: bar.activeFocus ? 2 : 1; color: bar.activeFocus ? Theme.red : Theme.creamA(0.18) }
        Row { anchors.centerIn: parent; spacing: 3; Repeater { model: 2; Rectangle { width: 2; height: 16; radius: 1; color: Theme.muted } } }
        MouseArea {
            anchors { fill: parent; margins: -10 }
            cursorShape: Qt.SplitHCursor; preventStealing: true
            onPressed: bar.forceActiveFocus()
            onPositionChanged: m => { if (pressed) bar.dragged(Math.max(0, Math.min(1, mapToItem(bar, m.x, m.y).x / bar.width))); }
        }
    }
}
