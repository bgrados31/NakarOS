import QtQuick
import Nakar.Parts

// A key combination drawn as keycaps: KeyCaps { keys: "Win Shift S" }. Separated by spaces.
Row {
    id: combo
    property string keys: ""
    spacing: 5
    height: 28
    Accessible.role: Accessible.StaticText; Accessible.name: keys.split(" ").join(" + ")
    Repeater {
        model: combo.keys ? combo.keys.split(" ") : []
        Rectangle {
            required property string modelData
            width: Math.max(28, word.implicitWidth + 16); height: 28; radius: Theme.r(9)
            color: Theme.creamA(0.07); border { width: 1; color: Theme.creamA(0.14) }
            Rectangle { x: 9; y: parent.height - 3; width: parent.width - 18; height: 1.5; radius: Theme.r(1); color: Theme.creamA(0.16) }
            Say { id: word; anchors.centerIn: parent; anchors.verticalCenterOffset: -1; size: 12.5; strong: 640; text: parent.modelData }
        }
    }
}
