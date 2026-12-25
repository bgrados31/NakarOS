import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Detail view for artist, album, user/public playlist, daily mix, or podcast.
Page {
    id: page
    required property var app
    readonly property var d: app.detail || ({})
    readonly property var tracks: d.tracks || []
    readonly property var albums: d.albums || []
    readonly property bool isArtist: d.kind === "artist"
    readonly property bool isPodcast: d.kind === "podcast"
    readonly property bool isOwned: !!d.owned

    // ── collection header ──
    Item {
        id: head
        objectName: "wide"
        width: parent.width
        height: Math.max(172, headInfo.implicitHeight + 36)
        readonly property bool narrow: width < 560

        Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(26) }

        CoverArt {
            id: cover
            x: 18
            y: 18
            width: head.narrow ? 96 : 136
            height: width
            radius: page.isArtist ? width / 2 : 18
            pixels: 360
            app: page.app
            cover: page.d.cover || ""
            seed: page.d.title || ""
            icon: page.isArtist ? "person" : page.isPodcast ? "mic" : "playlist"
        }

        Column {
            id: headInfo
            x: cover.x + cover.width + 20
            y: 18
            width: parent.width - x - 20
            spacing: 8

            Say {
                size: 12
                strong: 640
                color: Theme.accentText
                text: page.isArtist ? qsTr("Artist")
                    : page.isPodcast ? qsTr("Podcast")
                    : page.d.kind === "album" ? qsTr("Album")
                    : page.d.kind === "mix" ? qsTr("Daily mix")
                    : qsTr("Playlist")
            }
            Say {
                width: parent.width
                title: true
                size: head.narrow ? 20 : 26
                text: page.d.title || ""
            }
            Say {
                visible: text !== ""
                width: parent.width
                quiet: true
                size: 14
                text: [page.d.subtitle, page.tracks.length ? Format.plural(page.tracks.length, page.isPodcast ? qsTr("episode") : qsTr("song"), page.isPodcast ? qsTr("episodes") : qsTr("songs")) : ""].filter(s => s).join(" · ")
            }
            Say {
                visible: !!(page.d.description && page.d.description.trim() !== "")
                width: parent.width
                quiet: true
                size: 13
                wrapMode: Text.Wrap
                maximumLineCount: 2
                text: page.d.description || ""
            }

            Flow {
                width: parent.width
                spacing: 8
                RoundButton {
                    size: 38
                    filled: true
                    icon: "play"
                    label: qsTr("Play")
                    enabled: page.tracks.length > 0
                    onClicked: page.app.playList(page.tracks, 0, page.d.title, page.d.id, false)
                }
                RoundButton {
                    visible: page.tracks.length > 1 && !page.isPodcast
                    size: 38
                    soft: true
                    icon: "shuffle"
                    label: qsTr("Shuffle")
                    onClicked: page.app.playList(page.tracks, 0, page.d.title, page.d.id, true)
                }
                RoundButton {
                    visible: page.isArtist
                    size: 38
                    on: !!page.d.followed
                    icon: page.d.followed ? "heartFill" : "heart"
                    label: page.d.followed ? qsTr("Following") : qsTr("Follow")
                    onClicked: page.app.toggleFollow("artist", page.d)
                }
                RoundButton {
                    visible: page.isPodcast
                    size: 38
                    on: !!page.d.followed
                    icon: page.d.followed ? "heartFill" : "plus"
                    label: page.d.followed ? qsTr("Subscribed") : qsTr("Subscribe")
                    onClicked: page.d.followed ? page.app.unsubscribePodcast(page.d.id) : page.app.subscribePodcast(page.d.uri)
                }
                RoundButton {
                    visible: page.isOwned && !!page.d.canUndo
                    size: 38
                    icon: "undo"
                    label: qsTr("Undo")
                    onClicked: page.app.undoDetailPlaylist()
                }
                RoundButton {
                    id: plMore
                    visible: page.isOwned
                    size: 38
                    icon: "more"
                    tip: qsTr("Playlist options")
                    onClicked: page.app.menu.openFrom(plMore, Menus.playlistMenu(page.app, page.d), true)
                }
            }
        }
    }

    // ── tracks or episodes ──
    Column {
        visible: page.tracks.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: page.isPodcast ? qsTr("Episodes") : page.isArtist ? qsTr("Popular") : qsTr("Songs")
            count: String(page.tracks.length)
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: detTracks.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: detTracks
                y: 8
                width: parent.width
                Repeater {
                    model: page.tracks
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: page.d.kind !== "album"
                        showSource: page.isOwned
                        movable: page.isOwned
                        moveCount: page.tracks.length
                        menuCtx: page.isOwned ? ({ playlistId: page.d.id, playlistIndex: index }) : ({})
                        onActivated: page.app.playList(page.tracks, index, page.d.title, page.d.id)
                        onMoved: (a, b) => page.app.moveInPlaylist(page.d.id, a, b)
                    }
                }
            }
        }
    }

    // ── albums (on artist page) ──
    Column {
        visible: page.albums.length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Albums") }
        CardGrid {
            app: page.app
            items: page.albums
            want: 186
            onPicked: item => page.app.openCollection("album", item)
            onPlayPicked: item => page.app.openCollection("album", item)
        }
    }

    Item {
        visible: !page.app.detailLoading && !page.tracks.length && !page.albums.length
        width: parent.width
        height: 220
        Blank {
            icon: "music"
            title: qsTr("This collection is empty")
            text: page.isOwned ? qsTr("Drag files here or add songs from any menu.") : ""
        }
    }
}
