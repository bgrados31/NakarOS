import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A titled group of pieces. `most` leaves only the rows that fit and offers the rest; `add` puts a card to make a new one at the end.
Column {
    id: group
    required property var app
    property string title: ""
    property var list: []
    property int rows: 0                 // 0: all
    property string more: ""             // page that shows them all
    property string add: ""              // what the last card does
    property string addText: ""
    property string addHint: ""
    readonly property int most: rows > 0 ? rows * grid.n - (add ? 1 : 0) : list.length
    readonly property int shown: Math.min(list.length, most)
    readonly property real tall: Math.round(grid.w * 9 / 16) + 48
    width: parent ? parent.width : 0
    visible: list.length > 0 || add !== ""
    SectionHead {
        width: parent.width; text: group.title; count: group.list.length ? String(group.list.length) : ""
        tools: RoundButton { visible: group.more !== "" && group.list.length > group.shown; size: 32; soft: true; label: qsTr("See all"); onClicked: group.app.go(group.more) }
    }
    Item {
        width: parent.width; height: grid.tall(group.shown + (group.add ? 1 : 0), group.tall)
        Columns { id: grid; width: group.width; want: group.width < 560 ? 160 : 270; least: 1 }
        Repeater {
            model: group.shown
            PieceCard {
                required property int index
                app: group.app; piece: group.list[index] || ({ kind: "none" })
                x: grid.cellX(index); y: grid.cellY(index, group.tall); width: grid.w
            }
        }
        Item {
            id: plus
            visible: group.add !== ""
            objectName: visible ? "edge" : ""
            x: grid.cellX(group.shown); y: grid.cellY(group.shown, group.tall); width: grid.w; height: group.tall
            activeFocusOnTab: visible
            Accessible.role: Accessible.Button; Accessible.name: group.addText
            Keys.onReturnPressed: group.app.act(group.add)
            Keys.onSpacePressed: group.app.act(group.add)
            Rectangle {
                id: box
                width: parent.width; height: Math.round(width * 9 / 16); radius: Theme.r(20)
                color: Theme.fade(Theme.panel, mouse.containsMouse ? 0.92 : 0.6)
                border { width: plus.activeFocus ? 3 : 1; color: plus.activeFocus || mouse.containsMouse ? Theme.red : Theme.creamA(0.16) }
                Rectangle { anchors.centerIn: parent; width: 44; height: 44; radius: Theme.r(22); color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14); VIcon { anchors.centerIn: parent; name: "plus"; size: 22; color: Theme.accentText } }
            }
            Say { y: box.height + 8; width: parent.width; size: 14; strong: 640; text: group.addText }
            Say { y: box.height + 28; width: parent.width; quiet: true; size: 12.5; text: group.addHint }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: group.app.act(group.add) }
        }
    }
}
