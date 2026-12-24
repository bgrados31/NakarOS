// The front window: where to place it and what to do with it.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var w: nakar.windows
    spacing: 10
    function puts(how) { w.arrange(how); nakar.panel = "" }
    Say { width: parent.width; title: true; size: 17; text: root.w.activeTitle || qsTr("No window") }
    Grid {
        columns: 4; spacing: 8
        Repeater {
            // which slice of the screen it occupies: x, y, width, and height
            model: [["left", 0, 0, .5, 1, qsTr("Left half")], ["right", .5, 0, .5, 1, qsTr("Right half")], ["max", 0, 0, 1, 1, qsTr("Full screen")], ["center", .2, .18, .6, .64, qsTr("Center")],
                ["topLeft", 0, 0, .5, .5, qsTr("Top-left corner")], ["topRight", .5, 0, .5, .5, qsTr("Top-right corner")], ["bottomLeft", 0, .5, .5, .5, qsTr("Bottom-left corner")], ["bottomRight", .5, .5, .5, .5, qsTr("Bottom-right corner")]]
            Rectangle {
                id: place
                required property var modelData
                width: 70; height: 48; radius: 13; color: Theme.creamA(zone.containsMouse ? .16 : .08)
                Accessible.role: Accessible.Button; Accessible.name: modelData[5]
                Item { anchors { fill: parent; margins: 6 } Rectangle { x: place.modelData[1] * parent.width + 1; y: place.modelData[2] * parent.height + 1; width: place.modelData[3] * parent.width - 2; height: place.modelData[4] * parent.height - 2; radius: 7; color: zone.containsMouse ? Theme.red : Theme.creamA(.42); Behavior on color { ColorAnimation { duration: 120 } } } }
                MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.puts(place.modelData[0]) }
                Tip { shown: zone.containsMouse; text: place.modelData[5] }
            }
        }
    }
    Row {
        spacing: 4
        RoundButton { size: 36; icon: "pin"; tip: qsTr("Keep above"); onClicked: root.puts("above") }
        RoundButton { size: 36; icon: "window"; tip: qsTr("Picture-in-picture (pinned on all desktops)"); onClicked: { root.nakar.panel = ""; root.w.togglePip(-1) } }
        RoundButton { size: 36; icon: "full"; tip: qsTr("Fullscreen"); onClicked: root.puts("full") }
        RoundButton { size: 36; icon: "desktop"; tip: qsTr("Move to next display"); onClicked: root.puts("nextScreen") }
        RoundButton { size: 36; icon: "minus"; tip: qsTr("Minimize others"); onClicked: { root.nakar.panel = ""; root.w.minimizeOthers(-1) } }
        RoundButton { size: 36; icon: "grid"; tip: qsTr("See all windows"); onClicked: { root.nakar.panel = ""; root.w.overview() } }
        RoundButton { size: 36; icon: "speed"; tip: qsTr("Activity"); onClicked: { root.nakar.panel = ""; root.nakar.launch("activity") } }
        RoundButton { size: 36; icon: "close"; danger: true; tip: qsTr("Close"); onClicked: root.puts("close") }
    }
}
