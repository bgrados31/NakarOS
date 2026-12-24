import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Inside an album, artist, playlist, or genre: its cover art, what it is, and its tracks.
Tracks {
    id: page
    property var thing: null
    property var albums: []              // an artist's items
    required property var lib
    signal playAll(bool mixed)
    signal openedAlbum(var a)
    signal playedAlbum(var a)
    signal more(Item from)
    readonly property bool narrow: width < 620 || height < 440
    known: thing && thing.kind === "album" ? thing.artist : ""
    numbers: !!thing && thing.kind === "album"
    withAlbum: width >= 820 && !!thing && thing.kind !== "album"
    movable: !!thing && thing.kind === "list" && !thing.auto
    songs: thing ? thing.items : []
    header: Item {
        width: page.width; height: head.y + head.height + 32 + shelf.height
        Item {
            id: head
            objectName: "wide"
            x: page.edge; y: Theme.under; width: parent.width - 2 * page.edge; height: Math.max(art.height, words.height)
            RoundImage {
                id: art
                width: page.narrow ? 112 : 208; height: width
                radius: page.thing && page.thing.kind === "artist" ? width / 2 : page.narrow ? 16 : 24
                source: page.thing && page.thing.cover ? Format.url(page.thing.cover) : ""; pixels: 512
                seed: page.thing ? page.thing.title : ""; icon: page.thing ? page.thing.icon || (page.thing.kind === "artist" ? "person" : "music") : ""
            }
            Column {
                id: words
                anchors.left: art.right; anchors.leftMargin: page.narrow ? 16 : 24; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
                spacing: 5
                Say { size: 13; strong: 640; color: Theme.accentText; text: page.thing ? ({album: qsTr("Album"), artist: qsTr("Artist"), list: qsTr("Playlist", "short"), genre: qsTr("Genre")})[page.thing.kind] || "" : "" }
                Say { width: parent.width; title: true; size: page.narrow ? 23 : 38; wrapMode: Text.Wrap; maximumLineCount: 2; text: page.thing ? page.thing.title : "" }
                Say { width: parent.width; quiet: true; size: page.narrow ? 13 : 15; text: page.thing ? [page.thing.artist, page.thing.year || "", Format.plural(page.thing.items.length, qsTr("song"), qsTr("songs")), page.lib.span(page.thing.items)].filter(t => t).join("  ·  ") : "" }
                Item { width: 1; height: 8 }
                Row {
                    spacing: 8
                    visible: page.songs.length > 0
                    RoundButton { size: page.narrow ? 38 : 44; filled: true; icon: "play"; label: page.narrow ? "" : qsTr("Listen"); tip: page.narrow ? qsTr("Listen") : ""; onClicked: page.playAll(false) }
                    RoundButton { size: page.narrow ? 38 : 44; soft: true; icon: "shuffle"; label: page.narrow ? "" : qsTr("Shuffle"); tip: page.narrow ? qsTr("Shuffle") : ""; onClicked: page.playAll(true) }
                    RoundButton { id: dots; size: page.narrow ? 38 : 44; soft: true; icon: "more"; tip: qsTr("More"); onClicked: page.more(dots) }
                }
            }
        }
        Shelf {
            id: shelf
            y: head.y + head.height + 24; width: parent.width; want: page.narrow ? 120 : 150
            win: page.win; title: qsTr("Albums"); things: page.albums
            onOpened: a => page.openedAlbum(a)
            onPlayed: a => page.playedAlbum(a)
        }
    }
    footer: Item { width: 1; height: 120 }
}
