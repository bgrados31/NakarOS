import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Grid of albums, artists, or playlists.
GridView {
    id: grid
    required property var win
    property var things: []
    property real side: Theme.rim
    property real top_: Theme.under
    property real bottom_: 40
    readonly property Columns sets: Columns { width: grid.width - 2 * grid.side; want: grid.width < 600 ? 138 : 172; least: 2 }
    signal opened(var thing)
    signal played(var thing)
    signal menu(var thing, real x, real y)
    leftMargin: side; rightMargin: side - sets.gap - 0.5; topMargin: top_; bottomMargin: bottom_
    cellWidth: sets.w + sets.gap; cellHeight: sets.w + 50 + 24
    boundsBehavior: Flickable.StopAtBounds
    reuseItems: true
    model: things
    function toTop() { contentY = -topMargin; }
    delegate: Item {
        required property var modelData
        width: grid.cellWidth; height: grid.cellHeight
        CoverCard {
            win: grid.win; thing: parent.modelData; width: grid.sets.w; x: Math.round(parent.x) - parent.x; objectName: "edge"
            onOpened: grid.opened(thing)
            onPlayed: grid.played(thing)
            onMenu: (x, y) => { const p = mapToItem(null, x, y); grid.menu(thing, p.x, p.y); }
        }
    }
}
