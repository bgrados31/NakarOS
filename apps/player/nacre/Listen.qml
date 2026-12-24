import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Listen: continue from the last session, and auto-picked sections from the library (recent, new, genres, not played in a while).
Flickable {
    id: page
    required property var win
    required property var lib
    property real bottom_: 40
    signal opened(var thing)
    signal played(var thing)
    signal picked(var thing, int i)      // a single track from what was recently played
    signal mixed()
    signal menu(var thing, real x, real y)
    contentHeight: col.height + Theme.under + bottom_
    boundsBehavior: Flickable.StopAtBounds
    readonly property real side: Theme.rim
    readonly property real cell: width < 600 ? 138 : width < 1000 ? 158 : 176
    readonly property var now_: win.cur ? lib.byPath[win.curPath] || win.cur : lib.recentThings.length ? lib.recentThings[0] : null
    Column {
        id: col
        y: Theme.under; width: page.width
        // now playing or last played: large cover art and its tide
        Item {
            width: parent.width; height: hero.height + 24
            Item {
                id: hero
                x: page.side; width: parent.width - 2 * page.side; height: slim ? 132 : 232
                readonly property bool slim: page.width < 640
                Slab { id: base; objectName: "wide"; anchors.fill: parent; radius: 26 }
                RoundImage {
                    id: art
                    x: 16; y: 16; width: height; height: parent.height - 32; radius: 20
                    source: page.now_ && page.now_.cover ? Format.url(page.now_.cover) : page.win.cur ? page.win.cover : ""
                    seed: page.now_ ? page.now_.album || page.now_.title || page.now_.name || "" : "Nakar"; icon: mosaic.visible ? "" : "music" // untranslated
                }
                // nothing played yet: four of their albums
                Grid {
                    id: mosaic
                    visible: !page.now_ && page.lib.newAlbums.length >= 4
                    anchors.fill: art; columns: 2; spacing: 6
                    Repeater { model: mosaic.visible ? page.lib.newAlbums.slice(0, 4) : []; RoundImage { required property var modelData; width: (art.width - 6) / 2; height: width; radius: 14; pixels: 256; source: modelData.cover ? Format.url(modelData.cover) : ""; seed: modelData.title } }
                }
                Column {
                    anchors.left: art.right; anchors.leftMargin: hero.slim ? 14 : 26; anchors.right: after.visible ? after.left : parent.right; anchors.rightMargin: 20; anchors.verticalCenter: parent.verticalCenter
                    spacing: 4
                    Say { visible: !hero.slim; width: parent.width; size: 13; strong: 640; color: Theme.accentText; text: page.win.cur ? (page.win.playing ? qsTr("Now playing") : qsTr("Continue listening")) : page.now_ ? qsTr("Recently played") : qsTr("Your music") }
                    Say { width: parent.width; title: true; size: hero.slim ? 20 : 32; maximumLineCount: hero.slim ? 1 : 2; wrapMode: hero.slim ? Text.NoWrap : Text.Wrap; text: page.win.cur ? page.win.shownTitle : page.now_ ? page.now_.title : Format.plural(page.lib.items.length, qsTr("song"), qsTr("songs")) }
                    Say { visible: text !== ""; width: parent.width; quiet: true; size: hero.slim ? 13 : 15; text: page.win.cur ? [page.win.tagArtist || page.win.cur.artist, page.win.tagAlbum || page.win.cur.album].filter(t => t).join("  ·  ") : page.now_ ? page.now_.text || "" : page.lib.span(page.lib.items) }
                    Item { width: 1; height: hero.slim ? 4 : 12 }
                    Row {
                        spacing: 8
                        RoundButton { size: hero.slim ? 38 : 44; filled: true; icon: page.win.playing ? "pause" : "play"; label: page.win.cur ? (page.win.playing ? qsTr("Pause", "noun") : qsTr("Resume")) : qsTr("Listen"); onClicked: page.win.cur ? page.win.toggle() : page.now_ ? page.played(page.now_) : page.mixed() }
                        RoundButton { size: hero.slim ? 38 : 44; soft: true; icon: "shuffle"; label: page.width < 460 ? "" : qsTr("Shuffle all"); tip: page.width < 460 ? qsTr("Shuffle all") : ""; onClicked: page.mixed() }
                    }
                }
                // when there is room, what comes next; or the tracks from the last session
                Column {
                    id: after
                    readonly property var songs: hero.width < 860 ? [] : page.win.cur ? page.win.upNext.slice(0, 3).map(it => page.lib.byPath[it.path] || it) : page.now_ && (page.now_.items || []).length > 1 ? page.now_.items.slice(0, 3) : []
                    visible: songs.length > 0
                    anchors.right: parent.right; anchors.rightMargin: 16; y: 16
                    width: Math.round(Math.min(520, hero.width * 0.4))
                    Say { x: 12; height: 34; verticalAlignment: Text.AlignVCenter; size: 13; strong: 640; color: Theme.muted; text: page.win.cur ? qsTr("Up next") : qsTr("Tracks") }
                    Repeater {
                        model: after.songs
                        Item {
                            id: song
                            required property var modelData
                            required property int index
                            width: after.width; height: 55
                            Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(tap.containsMouse ? 0.06 : 0) }
                            RoundImage { id: pic; x: 12; anchors.verticalCenter: parent.verticalCenter; width: 40; height: 40; radius: 11; pixels: 128; icon: "music"; source: song.modelData.cover ? Format.url(song.modelData.cover) : ""; seed: song.modelData.album || song.modelData.title || "" }
                            Column {
                                anchors.left: pic.right; anchors.leftMargin: 12; anchors.right: long.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                                Say { width: parent.width; strong: 620; text: song.modelData.title || song.modelData.name || "" }
                                Say { visible: text !== ""; width: parent.width; quiet: true; size: 12.5; text: song.modelData.artist || "" }
                            }
                            Say { id: long; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13; text: song.modelData.dur ? Format.clock(song.modelData.dur) : "" }
                            MouseArea { id: tap; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.win.cur ? page.win.playNow(song.modelData.path) : page.picked(page.now_, song.index) }
                        }
                    }
                }
            }
        }
        component Line: Shelf {
            width: col.width; win: page.win; want: page.cell
            onOpened: t => page.opened(t)
            onPlayed: t => page.played(t)
            onMenu: (t, x, y) => page.menu(t, x, y)
        }
        Line { title: qsTr("Recent"); things: page.lib.recentThings }
        Line { title: qsTr("New in your music"); things: page.lib.newAlbums }
        Line { title: qsTr("Not played in a while"); things: page.lib.forgotten }
        Line { title: qsTr("Playlists"); things: page.lib.lists.filter(l => l.items.length) }
        Line { title: qsTr("By genre"); things: page.lib.genres }
    }
}
