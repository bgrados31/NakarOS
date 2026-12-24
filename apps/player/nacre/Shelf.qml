import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A row of cover art with its title. Items fit cleanly line to line; if there are more, arrows page to the next ones.
Item {
    id: shelf
    required property var win
    property string title: ""
    property var things: []
    property real want: 168              // roughly the width of one cover art card
    property real side: Theme.rim
    readonly property Columns sets: Columns { width: shelf.width - 2 * shelf.side; want: shelf.want; least: 2 }
    readonly property real cell: sets.w
    signal opened(var thing)
    signal played(var thing)
    signal menu(var thing, real x, real y)
    visible: things.length > 0
    height: visible ? head.height + cell + 50 + 24 : 0
    SectionHead {
        id: head
        x: shelf.side; width: parent.width - 2 * shelf.side; text: shelf.title
        tools: Row {
        y: -3; spacing: 2; visible: row.contentWidth > row.width + 1
            RoundButton { size: 32; icon: "left"; enabled: !row.atXBeginning; onClicked: slide.go(-1) }
            RoundButton { size: 32; icon: "right"; enabled: !row.atXEnd; onClicked: slide.go(1) }
        }
    }
    NumberAnimation {
        id: slide
        target: row; property: "contentX"; duration: Theme.plain ? 0 : 320; easing.type: Easing.OutCubic
        function go(d) { stop(); to = Math.max(row.originX, Math.min(row.originX + row.contentWidth - row.width, row.contentX + d * (row.width + shelf.sets.gap))); start(); }
    }
    ListView {
        id: row
        x: shelf.side; y: head.height; width: parent.width - 2 * shelf.side; height: shelf.cell + 50; clip: true
        orientation: ListView.Horizontal; spacing: shelf.sets.gap; boundsBehavior: Flickable.StopAtBounds
        model: shelf.things
        delegate: CoverCard {
            required property var modelData
            win: shelf.win; thing: modelData; width: shelf.cell; objectName: "row"
            onOpened: shelf.opened(modelData)
            onPlayed: shelf.played(modelData)
            onMenu: (x, y) => { const p = mapToItem(null, x, y); shelf.menu(modelData, p.x, p.y); }
        }
    }
}
