import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Progressive unified search: shows results as they arrive from each source and reports failures.
Page {
    id: page
    required property var app
    readonly property var filters: Menus.searchFilters()
    readonly property bool hasAny: (app.searchSongs || []).length > 0
        || (app.searchAlbums || []).length > 0
        || (app.searchArtists || []).length > 0
        || (app.searchPlaylists || []).length > 0
        || (app.searchPodcasts || []).length > 0
        || (app.searchRadios || []).length > 0

    // ── source filters ──
    Row {
        objectName: "row"
        spacing: 8
        Segments {
            options: page.filters
            current: page.app.searchFilter
            onPicked: id => page.app.setSearchFilter(id)
        }
        Say {
            visible: page.app.searchLoading
            anchors.verticalCenter: parent.verticalCenter
            quiet: true
            size: 13
            text: qsTr("Searching…")
        }
    }

    // ── warnings for sources that failed (the rest keep working) ──
    Notice {
        visible: (page.app.searchErrors || []).length > 0
        objectName: "wide"
        width: parent.width
        icon: "info"
        ink: Theme.gold
        title: qsTr("Some sources couldn't respond")
        text: (page.app.searchErrors || []).map(e => Menus.sourceLabel(e.source) + ": " + e.error).join(" · ")
    }

    // ── canciones ──
    Column {
        visible: (page.app.searchSongs || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Songs")
            count: String((page.app.searchSongs || []).length)
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: songsCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: songsCol
                y: 8
                width: parent.width
                Repeater {
                    model: page.app.searchSongs || []
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: true
                        showSource: true
                        onActivated: page.app.playList(page.app.searchSongs, index, qsTr("Search: %1").arg(page.app.query), "search:" + page.app.query)
                    }
                }
            }
        }
    }

    // ── artistas ──
    Column {
        visible: (page.app.searchArtists || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Artists") }
        CardGrid {
            app: page.app
            items: page.app.searchArtists || []
            want: 164
            onPicked: item => page.app.openCollection("artist", item)
            onPlayPicked: item => page.app.openCollection("artist", item)
        }
    }

    // ── albums ──
    Column {
        visible: (page.app.searchAlbums || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Albums") }
        CardGrid {
            app: page.app
            items: page.app.searchAlbums || []
            want: 186
            onPicked: item => page.app.openCollection("album", item)
            onPlayPicked: item => page.app.openCollection("album", item)
        }
    }

    // ── public playlists ──
    Column {
        visible: (page.app.searchPlaylists || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Playlists") }
        CardGrid {
            app: page.app
            items: page.app.searchPlaylists || []
            want: 186
            onPicked: item => page.app.openCollection("playlist", item)
            onPlayPicked: item => page.app.openCollection("playlist", item)
        }
    }

    // ── podcasts ──
    Column {
        visible: (page.app.searchPodcasts || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Podcasts") }
        CardGrid {
            app: page.app
            items: page.app.searchPodcasts || []
            want: 186
            onPicked: item => page.app.openCollection("podcast", item)
            onPlayPicked: item => page.app.openCollection("podcast", item)
        }
    }

    // ── radios ──
    Column {
        visible: (page.app.searchRadios || []).length > 0
        width: parent.width
        spacing: 12
        SectionHead { width: parent.width; text: qsTr("Radio") }
        CardGrid {
            app: page.app
            items: page.app.searchRadios || []
            want: 186
            onPicked: item => page.app.playTrack(item, item.title, item.id)
            onPlayPicked: item => page.app.playTrack(item, item.title, item.id)
        }
    }

    Item {
        visible: !page.app.searchLoading && !page.hasAny
        width: parent.width
        height: 260
        Blank {
            icon: "search"
            title: qsTr("No results for “%1”").arg(page.app.query)
            text: page.app.offline
                ? qsTr("You're offline: searched only your device's music.")
                : qsTr("Try different words or check the filters above.")
        }
    }
}
