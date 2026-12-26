// The chosen keyboard, drawn as it is printed: a glance is enough to know whether it is yours, and the keys light up when they are pressed.
// `rows`: four, of { code, low, high, alt }, from `nakar installer keyboard`.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: board
    property var rows: []
    property var down: ({})              // the ones being pressed
    function press(code) { const d = Object.assign({}, down); d[code] = true; down = d; rest.restart(); }
    Timer { id: rest; interval: 260; onTriggered: board.down = ({}) }
    readonly property real unit: (width - 24) / 15
    height: 4 * unit * 0.86 + 24
    // How wide the plain keys at each end are, and the numbers of the ones that can be told apart: Backspace, Tab, Caps, Enter, and both Shifts
    readonly property var edges: [[0, 2], [1.5, 1.5], [1.8, 1.2], [rows.length && rows[3].length > 10 ? 1.3 : 2.3, 2.7]]
    readonly property var ends: [[0, 14], [15, 28], [58, 28], [42, 54]]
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
            Cap { visible: line.side[0] > 0; width: line.side[0] * board.unit - 4; height: parent.height - 4; code: board.ends[line.index][0] }
            Repeater {
                model: line.modelData
                Cap {
                    required property var modelData
                    required property int index
                    readonly property real each: line.middle * board.unit / line.modelData.length
                    x: line.side[0] * board.unit + index * each; width: each - 4; height: line.height - 4
                    low: modelData.low; high: modelData.high; alt: modelData.alt; code: modelData.code; named: true
                }
            }
            Cap { anchors.right: parent.right; width: line.side[1] * board.unit; height: parent.height - 4; code: board.ends[line.index][1] }
        }
    }
    component Cap: Rectangle {
        property string low: ""
        property string high: ""
        property string alt: ""
        property int code: 0
        property bool named: false
        readonly property bool hit: !!board.down[code]
        readonly property bool both: high !== "" && height >= 34      // smaller, the two signs would run into each other
        radius: 8; color: hit ? Theme.red : named ? Theme.panel : Theme.creamA(0.06); border { width: 1; color: hit ? Theme.red : Theme.creamA(0.08) }
        scale: hit && !Theme.plain ? 0.94 : 1
        Behavior on scale { NumberAnimation { duration: 90 } }
        Behavior on color { ColorAnimation { duration: 120 } }
        readonly property color ink: hit ? Theme.redText : Theme.cream
        Say { x: parent.alt && parent.both ? 8 : (parent.width - width) / 2; y: (parent.height - height) / 2 + (parent.both ? 7 : 0); size: board.unit < 36 ? 12 : 14; strong: 620; color: parent.ink; text: parent.low }
        Say { visible: parent.both; x: parent.alt ? 8 : (parent.width - width) / 2; y: 3; size: 11; color: parent.hit ? Theme.redText : Theme.muted; text: parent.high }
        // With AltGr, where it is printed: below on the right
        Say { visible: parent.both && parent.alt !== "" && parent.width >= 36; anchors { right: parent.right; rightMargin: 7; bottom: parent.bottom; bottomMargin: 4 } size: 11; color: parent.hit ? Theme.redText : Theme.accentText; text: parent.alt }
    }
}
