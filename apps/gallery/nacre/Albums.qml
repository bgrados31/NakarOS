import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Albums created by the user and their photo folders.
Flickable {
    id: page
    required property var lib
    signal opened(string id)
    signal create()
    signal menuAsked(var album, real x, real y)
    readonly property real side: Theme.rim
    Columns { id: sets; width: page.width - 2 * page.side; want: 212; least: 2 }
    contentHeight: col.y + col.implicitHeight + 24
    boundsBehavior: Flickable.StopAtBounds
    component Shelf: Column {
        id: shelf
        property string title: ""
        property var list: []
        width: page.width - 2 * page.side; spacing: 0
        SectionHead { width: parent.width; text: shelf.title }
        Item {
            width: parent.width; height: childrenRect.height
            Repeater {
                model: shelf.list
                AlbumCard {
                    id: card
                    required property var modelData
                    required property int index
                    objectName: "edge"
                    x: sets.cellX(index); y: Math.floor(index / sets.n) * (height + 24)
                    lib: page.lib; width: sets.w; album: modelData.items ? modelData : null
                    onOpened: album ? page.opened(album.id) : page.create()
                    onMenu: (x, y) => { if (album) { const p = card.mapToItem(page, x, y); page.menuAsked(album, p.x, p.y - page.contentY + page.contentY); } }
                }
            }
        }
    }
    Column {
        id: col
        x: page.side; y: Theme.under; spacing: 24
        Shelf { title: qsTr("My albums"); list: [{}].concat(page.lib.albums) }
        Shelf { visible: page.lib.folders.length > 0; title: qsTr("Folders"); list: page.lib.folders }
    }
}
