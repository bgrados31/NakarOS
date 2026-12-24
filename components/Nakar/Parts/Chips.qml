import QtQuick

// Visible options where one is chosen; the selected one is bright. `options`: [{ id, label, can }], and `can: false` disables it.
Grid {
    id: chips
    property var options: []
    property var current: ""
    property int perRow: options.length
    signal picked(var id)
    columns: Math.max(1, perRow); spacing: 6
    readonly property real cellW: Math.floor((width - spacing * (columns - 1)) / columns)
    Repeater {
        model: chips.options
        Rectangle {
            id: chip
            required property var modelData
            readonly property bool on: chips.current === modelData.id
            readonly property bool can: modelData.can !== false
            width: chips.cellW; height: 32; radius: Math.min(Theme.radius, 10)
            opacity: can ? 1 : 0.35
            color: on ? Theme.creamA(0.92) : Theme.creamA(mouse.containsMouse && can ? 0.13 : 0.05)
            border.width: on ? 0 : 1; border.color: Theme.creamA(0.2)
            Behavior on color { ColorAnimation { duration: 120 } }
            Text {
                anchors.centerIn: parent
                width: parent.width - 6; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
                text: chip.modelData.label; color: chip.on ? Theme.nav : Theme.cream
                font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: Theme.angular ? 0.8 : 0
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: chip.can ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: if (chip.can) chips.picked(chip.modelData.id) }
        }
    }
}
