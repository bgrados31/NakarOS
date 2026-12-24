// The chosen keyboard, drawn: a glance is enough to know whether it is yours. `rows` are the four rows, "plain shifted" per key.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: board
    property var rows: []
    readonly property real unit: (width - 24) / 15
    height: 4 * unit * 0.86 + 24
    readonly property var edges: [[0, 2], [1.5, 1.5], [1.8, 2.2], [1.3, 2.7]]      // how wide the plain keys at each end are
    Slab { anchors.fill: parent; radius: 22 }
    Repeater {
        model: board.rows
        Item {
            id: line
            required property var modelData
            required property int index
            readonly property var side: board.edges[index]
            readonly property real middle: 15 - side[0] - side[1]
            x: 12; y: 12 + index * board.unit * 0.86; width: board.width - 24; height: board.unit * 0.86
            Cap { visible: line.side[0] > 0; width: line.side[0] * board.unit - 4; height: parent.height - 4 }
            Repeater {
                model: line.modelData
                Cap {
                    required property string modelData
                    required property int index
                    readonly property real each: line.middle * board.unit / line.modelData.length
                    x: line.side[0] * board.unit + index * each; width: each - 4; height: line.height - 4
                    low: modelData[0]; high: modelData[1] || ""
                }
            }
            Cap { anchors.right: parent.right; width: line.side[1] * board.unit; height: parent.height - 4 }
        }
    }
    component Cap: Rectangle {
        property string low: ""
        property string high: ""
        readonly property bool both: high !== "" && height >= 34      // smaller, the two signs would run into each other
        radius: 8; color: low ? Theme.panel : Theme.creamA(0.06); border { width: 1; color: Theme.creamA(0.08) }
        Say { anchors.centerIn: parent; anchors.verticalCenterOffset: parent.both ? 6 : 0; size: board.unit < 36 ? 12 : 14; strong: 620; text: parent.low }
        Say { visible: parent.both; anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 3 } size: 11; quiet: true; text: parent.high }
    }
}
