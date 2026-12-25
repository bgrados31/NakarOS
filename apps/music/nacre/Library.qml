import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Library: Liked, Playlists, Computer music (paged for 50,000+ tracks), Albums, Artists, History, and Most played.
Page {
    id: page
    required property var app
    readonly property string sec: app.libSection
    readonly property var subTabs: Menus.libTabs()
    readonly property bool isTrackList: sec === "likes" || sec === "local" || sec === "history" || sec === "top"

    // ── subsections and actions bar ──
    Flow {
        objectName: "row"
        width: parent.width
        spacing: 8
        Repeater {
            model: page.subTabs
            RoundButton {
                required property var modelData
                size: 36
                label: modelData.label
                on: page.sec === modelData.id
                onClicked: page.app.setLibSection(modelData.id)
            }
        }
    }

    // ── title, filter, and buttons in a single row (two only in narrow window < 680) ──
    Item {
        id: libBar
        objectName: "wide"
        width: parent.width
        readonly property bool hasFilter: page.sec === "local" || page.sec === "likes" || page.sec === "albums" || page.sec === "artists"
        readonly property bool stacked: hasFilter && width < 680
        height: stacked ? 90 : 44

        Row {
            id: libTitleRow
            height: 44
            spacing: 10
            Say {
                anchors.verticalCenter: parent.verticalCenter
                title: true
                size: 18
                text: {
                    const found = page.subTabs.find(t => t.id === page.sec);
                    return found ? found.label : qsTr("Library");
                }
            }
            Say {
                anchors.verticalCenter: parent.verticalCenter
                quiet: true
                size: 13
                text: page.sec === "playlists"
                    ? Format.plural((page.app.playlists || []).length, qsTr("playlist"), qsTr("playlists"))
                    : page.app.libTotal > 0
                    ? Format.plural(page.app.libTotal, qsTr("item"), qsTr("items"))
                    : ""
            }
        }

        TextField {
            id: filterField
            visible: libBar.hasFilter
            x: libBar.stacked ? 0 : Math.max(libTitleRow.implicitWidth + 16, libActions.x - width - 10)
            y: libBar.stacked ? 48 : 1
            width: libBar.stacked
                 ? libBar.width
                 : Math.max(150, Math.min(260, libActions.x - libTitleRow.implicitWidth - 26))
            icon: "search"
            hint: qsTr("Filter…")
            text: page.app.libQuery
            onTextChanged: if (text !== page.app.libQuery) { page.app.libQuery = text; libFilterTimer.restart(); }
            onAccepted: { libFilterTimer.stop(); page.app.loadLibSection(false); }
        }
        Timer { id: libFilterTimer; interval: 160; onTriggered: page.app.loadLibSection(false) }

        Row {
            id: libActions
            anchors.right: parent.right
            y: 4
            spacing: 6
            RoundButton {
                visible: page.sec === "playlists"
                size: 34
                filled: true
                icon: "plus"
                label: qsTr("New playlist")
                onClicked: page.app.act("createPlaylist")
            }
            RoundButton {
                visible: page.sec === "playlists"
                size: 34
                icon: "download"
                label: qsTr("Import")
                onClicked: page.app.chooseImportPlaylist()
            }
            RoundButton {
                visible: page.sec === "local"
                size: 34
                icon: "refresh"
                label: qsTr("Rescan")
                onClicked: page.app.act("rescanLocal")
            }
            RoundButton {
                visible: page.isTrackList && (page.app.libTracks || []).length > 0
                size: 34
                filled: true
                icon: "play"
                label: qsTr("Play all")
                onClicked: page.app.playList(page.app.libTracks, 0, qsTr("Library"), "lib:" + page.sec)
            }
        }
    }

    // ── user and local playlists (.m3u8) ──
    CardGrid {
        visible: page.sec === "playlists" && (page.app.playlists || []).length > 0
        app: page.app
        items: page.app.playlists || []
        want: 186
        onPicked: item => page.app.openCollection("playlist", item)
        onPlayPicked: item => page.app.openCollection("playlist", item)
    }

    // ── albums ──
    CardGrid {
        visible: page.sec === "albums" && (page.app.libAlbums || []).length > 0
        app: page.app
        items: page.app.libAlbums || []
        want: 186
        onPicked: item => page.app.openCollection("album", item)
        onPlayPicked: item => page.app.openCollection("album", item)
    }

    // ── artistas ──
    CardGrid {
        visible: page.sec === "artists" && (page.app.libArtists || []).length > 0
        app: page.app
        items: page.app.libArtists || []
        want: 164
        onPicked: item => page.app.openCollection("artist", item)
        onPlayPicked: item => page.app.openCollection("artist", item)
    }

    // ── track lists (Liked, Computer, History, Most played) ──
    Item {
        visible: page.isTrackList && (page.app.libTracks || []).length > 0
        objectName: "wide"
        width: parent.width
        height: tracksCol.implicitHeight + 16

        Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }

        Column {
            id: tracksCol
            y: 8
            width: parent.width
            Repeater {
                model: page.app.libTracks || []
                TrackRow {
                    required property var modelData
                    required property int index
                    app: page.app
                    track: modelData.track ? modelData.track : modelData
                    index: index
                    showCover: true
                    showSource: page.sec !== "local"
                    onActivated: {
                        const all = (page.app.libTracks || []).map(x => x.track ? x.track : x);
                        page.app.playList(all, index, qsTr("Library"), "lib:" + page.sec);
                    }
                }
            }
        }
    }

    // Pagination for large collections (50,000+ tracks)
    Item {
        visible: page.isTrackList && (page.app.libTracks || []).length < page.app.libTotal
        width: parent.width
        height: 44
        RoundButton {
            anchors.centerIn: parent
            size: 38
            soft: true
            label: page.app.libLoading ? qsTr("Loading…") : qsTr("Load more (%1 of %2)").arg((page.app.libTracks || []).length).arg(page.app.libTotal)
            enabled: !page.app.libLoading
            onClicked: page.app.loadLibSection(true)
        }
    }

    // ── empty state ──
    Item {
        visible: !page.app.libLoading && (
            (page.sec === "playlists" && !(page.app.playlists || []).length)
            || (page.sec === "albums" && !(page.app.libAlbums || []).length)
            || (page.sec === "artists" && !(page.app.libArtists || []).length)
            || (page.isTrackList && !(page.app.libTracks || []).length)
        )
        width: parent.width
        height: 260
        Blank {
            icon: page.sec === "playlists" ? "playlist" : "music"
            title: page.sec === "playlists" ? qsTr("No playlists yet")
                 : page.sec === "likes" ? qsTr("No liked songs yet")
                 : page.sec === "local" ? qsTr("No music found in your folder")
                 : qsTr("Nothing here yet")
            text: page.sec === "playlists"
                ? qsTr("Create a playlist mixing local songs, online tracks, radio, or podcasts, or import an M3U or CSV file.")
                : qsTr("Music you play or save will appear here.")
            action: page.sec === "playlists" ? qsTr("Create new playlist") : page.sec === "local" ? qsTr("Open audio file") : ""
            onClicked: page.sec === "playlists" ? page.app.act("createPlaylist") : page.app.chooseFiles()
        }
    }
}
