// The chosen keyboard, drawn as it is printed: a glance is enough to know whether it is yours, and each key sinks when it is pressed.
// `rows`: four, of { code, low, high, alt }, from `nakar installer keyboard`.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: board
    property var rows: []
    property var down: ({})              // the ones being pressed
    property int signs: 0                // which signs count now: 0, alone; 1, with Shift; 2, with AltGr
    signal typed(var key)                // with the pointer
    function hold(code, on) { const d = Object.assign({}, down); if (on) d[code] = true; else delete d[code]; down = d; }
    function find(code) { for (const r of rows) for (const k of r) if (k.code === code) return k; return null; }
    function spot(code) { for (let i = 0; i < lines.count; i++) { const p = lines.itemAt(i).spot(code); if (p) return p; } return null; }
    readonly property real gap: 7
    readonly property real unit: (width + gap) / 15
    height: 4 * 55
    // How wide the plain keys at each end are, and the numbers of the ones that can be told apart: Backspace, Tab, Caps, Enter, and both Shifts
    readonly property var edges: [[0, 1.75], [1.45, 1.45], [1.75, 1.05], [rows.length && rows[3].length > 10 ? 1.25 : 2.25, 2.55]]
    readonly property var ends: [[0, 14], [15, 28], [58, 28], [42, 54]]
    transform: Rotation { origin { x: board.width / 2; y: board.height / 2 } axis { x: 1; y: 0; z: 0 } angle: 18 }
    Repeater {
        id: lines
        model: board.rows
        Item {
            id: line
            required property var modelData
            required property int index
            readonly property var side: board.edges[index]
            readonly property real each: (15 - side[0] - side[1]) * board.unit / modelData.length
            function spot(code) { const i = modelData.findIndex(k => k.code === code); return i < 0 ? null : mapToItem(null, side[0] * board.unit + (i + 0.5) * each, 24); }
            y: index * 55; width: board.width; height: 48
            Cap { visible: line.side[0] > 0; width: line.side[0] * board.unit - board.gap; code: board.ends[line.index][0] }
            Repeater {
                model: line.modelData
                Cap {
                    required property var modelData
                    required property int index
                    x: line.side[0] * board.unit + index * line.each; width: line.each - board.gap
                    low: modelData.low; high: modelData.high; alt: modelData.alt; code: modelData.code; named: true
                    onPicked: board.typed(modelData)
                }
            }
            Cap { x: board.width - width; width: line.side[1] * board.unit - board.gap; code: board.ends[line.index][1] }
        }
    }
    component Cap: Item {
        id: cap
        property string low: ""
        property string high: ""
        property string alt: ""
        property int code: 0
        property bool named: false
        signal picked()
        readonly property bool hit: !!board.down[code] || touch.pressed
        readonly property bool both: high !== ""
        height: 48
        Rectangle { y: 5; width: parent.width; height: 48; radius: 11; color: cap.named ? "#7da3a7" : "#4078a5aa" }
        Rectangle {
            id: top
            y: cap.hit ? 5 : 0; width: parent.width; height: 48; radius: 11
            color: cap.hit ? Ink.red : !cap.named ? "#3a5a62" : touch.containsMouse ? "white" : "#e6f1ef"
            Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 70 } }
            Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 110 } }
            Line { x: cap.both ? 9 : (parent.width - width) / 2; y: cap.both ? parent.height - height - 5 : (parent.height - height) / 2; size: cap.both ? 13 : 15; strong: 650; color: Ink.deep; opacity: cap.both && board.signs ? 0.25 : 1; text: cap.low }
            Line { visible: cap.both; x: 9; y: 5; size: 13; strong: 650; color: Ink.deep; opacity: board.signs === 2 ? 0.25 : board.signs === 1 ? 1 : 0.7; text: cap.high }
            // With AltGr, where it is printed: below on the right. Only what people look for: the rest is not printed on real keys either
            Line { visible: text !== "" && parent.width > 34; anchors { right: parent.right; rightMargin: 8; bottom: parent.bottom; bottomMargin: 5 } size: 13; strong: 650; color: cap.hit ? Ink.deep : "#b93a1e"; opacity: board.signs === 1 ? 0.25 : 1; text: /^[@#\\|~{}[\]€^`]$/.test(cap.alt) ? cap.alt : "" }
        }
        MouseArea { id: touch; anchors.fill: parent; enabled: cap.named; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPressed: cap.picked() }
    }
}
