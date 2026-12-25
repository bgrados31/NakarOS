import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// A list, an album, an artist or a podcast: its summary on top, like a career, and its songs as matches. In low windows the summary goes up with them.
Item {
    id: page
    required property var app
    property int pad: 36
    property int foot: 100
    readonly property var d: app.detail || ({})
    readonly property var songs: d.tracks || []
    readonly property bool podcast: d.kind === "podcast"
    readonly property bool artist: d.kind === "artist"
    readonly property bool owned: !!d.owned
    readonly property bool tall: height >= 640
    readonly property real total: songs.reduce((a, s) => a + (s.dur || 0), 0)
    readonly property string from: app.navStack.length ? app.navStack[app.navStack.length - 1].title : (Menus.mainTabs().find(t => t.id === app.page) || Menus.mainTabs()[0]).label
    function long(ms) { const m = Math.round(ms / 60000), h = Math.floor(m / 60); return h ? qsTr("%1 h %2 min").arg(h).arg(m % 60) : qsTr("%1 min").arg(m); }

    SongList {
        id: rows
        x: page.pad; y: page.tall ? summary.height : 0; width: parent.width - 2 * page.pad; height: parent.height - y
        topMargin: page.tall ? 0 : summary.height; bottomMargin: page.foot + 12
        app: page.app; songs: page.songs; movable: page.owned ? 0 : -1; removable: page.owned
        ctx: i => page.owned ? ({ playlistId: page.d.id, playlistIndex: i }) : ({})
        onActivated: i => page.app.playList(page.songs, i, page.d.title, page.d.id)
        onMoved: (a, b) => page.app.moveInPlaylist(page.d.id, a, b)
        onRemoved: i => page.app.removeFromPlaylist(page.d.id, i)
        footer: Item {
            readonly property var albums: page.d.albums || []
            width: rows.width; height: albums.length ? 330 : 0
            OfferRow { y: 24; width: parent.width; app: page.app; title: qsTr("Albums"); items: parent.albums.map(a => Object.assign({ kind: "album" }, a)); onPicked: it => page.app.openCollection("album", it); onPlayPicked: it => page.app.playCollection("album", it) }
        }
    }
    ScrollBar { target: rows; anchors.right: parent.right; anchors.rightMargin: 3; y: rows.y; height: rows.height - page.foot }

    Item {
        id: summary
        readonly property bool wide: width >= 900
        readonly property int side: wide ? 186 : width >= 600 ? 132 : 96
        readonly property real textX: page.pad + side + 28
        width: parent.width; height: wide ? 276 : 64 + side + 16 + small.height + 12
        y: page.tall ? 0 : Math.min(0, -(rows.contentY + rows.topMargin))
        Row {
            x: page.pad; y: 18; spacing: 8; opacity: back.containsMouse ? 1 : 0.9
            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "back"; size: 14; color: back.containsMouse ? Theme.red : Theme.cream }
            Words { width: Math.min(implicitWidth, summary.width - 120); text: page.from.toUpperCase(); color: back.containsMouse ? Theme.red : Theme.cream; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.5 }
            MouseArea { id: back; parent: summary; x: page.pad - 6; y: 8; width: parent.width > 0 ? 220 : 0; height: 36; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.app.goBack() }
        }
        CoverArt {
            x: page.pad; y: 56; width: summary.side; height: width
            app: page.app; pixels: 400; radius: page.artist ? width / 2 : 0; cover: page.d.cover || ""; seed: page.d.title || ""; icon: page.artist ? "person" : page.podcast ? "mic" : "music"
            Rectangle { anchors.fill: parent; radius: parent.radius; color: "transparent"; border.width: 2; border.color: Theme.creamA(0.5) }
        }
        Column {
            id: words
            x: summary.textX; y: summary.wide ? 52 : 56 + Math.max(0, (summary.side - height) / 2); width: parent.width - x - page.pad
            Words { text: (page.artist ? qsTr("Artist") : page.podcast ? qsTr("Podcast") : page.d.kind === "album" ? qsTr("Album") : page.d.kind === "mix" ? qsTr("Daily mix") : qsTr("Playlist")).toUpperCase(); color: Theme.red; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 2.5 }
            Words { width: parent.width; big: true; text: (page.d.title || "").toUpperCase(); font.pixelSize: summary.wide ? 64 : summary.width >= 600 ? 48 : 34 }
            Words { visible: text !== ""; width: parent.width; text: (page.d.subtitle || page.d.description || "").toUpperCase(); color: Theme.creamA(0.7); font.pixelSize: summary.wide ? 14 : 12; font.weight: Font.DemiBold; font.letterSpacing: 1.2 }
        }
        component Stat: Rectangle {
            property string name: ""
            property string value: ""
            width: summary.wide ? 150 : 130; height: summary.wide ? 58 : 46; color: Theme.fade(Theme.panel, 0.9); border.width: 1; border.color: Theme.creamA(0.1)
            Column { x: 12; anchors.verticalCenter: parent.verticalCenter
                Words { text: parent.parent.name.toUpperCase(); color: Theme.muted; font.pixelSize: summary.wide ? 11 : 10; font.weight: Font.Bold; font.letterSpacing: 1.5 }
                Words { big: true; text: parent.parent.value; font.pixelSize: summary.wide ? 28 : 22 } }
        }
        Row {
            id: stats
            parent: summary.wide ? summary : small; x: summary.wide ? summary.textX : 0; y: summary.wide ? 184 : 0; spacing: 12; visible: summary.width >= 600
            Stat { name: page.podcast ? qsTr("Episodes") : qsTr("Songs"); value: page.app.detailLoading ? "…" : String(page.songs.length) }
            Stat { visible: page.total > 0; name: qsTr("Duration"); value: page.long(page.total) }
        }
        Row {
            id: tools
            parent: summary.wide ? summary : small
            x: summary.wide ? summary.width - width - page.pad : 0; y: summary.wide ? 190 : stats.visible ? 56 : 0; spacing: 10
            readonly property bool slight: !summary.wide
            BarButton { visible: page.owned && !!page.d.canUndo; anchors.verticalCenter: parent.verticalCenter; icon: "undo"; tip: qsTr("Undo"); onActivated: page.app.undoDetailPlaylist() }
            BarButton { id: more; visible: page.owned; anchors.verticalCenter: parent.verticalCenter; icon: "more"; tip: qsTr("Playlist options"); onActivated: page.app.menu.openFrom(more, Menus.playlistMenu(page.app, page.d), true) }
            BigButton { visible: page.artist; small: tools.slight; on: !!page.d.followed; text: page.d.followed ? qsTr("Following") : qsTr("Follow"); onClicked: page.app.toggleFollow("artist", page.d) }
            BigButton { visible: page.podcast; small: tools.slight; on: !!page.d.followed; text: page.d.followed ? qsTr("Subscribed") : qsTr("Subscribe"); onClicked: page.d.followed ? page.app.unsubscribePodcast(page.d.id) : page.app.subscribePodcast(page.d.uri) }
            BigButton { visible: !page.podcast && page.songs.length > 1; small: tools.slight; text: qsTr("Shuffle"); onClicked: page.app.playList(page.songs, 0, page.d.title, page.d.id, true) }
            BigButton { primary: true; small: tools.slight; enabled: page.songs.length > 0; text: qsTr("Play"); onClicked: page.app.playList(page.songs, 0, page.d.title, page.d.id, false) }
        }
        Item { id: small; visible: !summary.wide; x: page.pad; y: 56 + summary.side + 14; width: parent.width - 2 * page.pad; height: summary.wide ? 0 : stats.visible ? 92 : 36 }
    }
    Item {
        anchors { fill: parent; topMargin: summary.height; bottomMargin: page.foot }
        visible: !page.songs.length && !(page.d.albums || []).length
        Words { visible: page.app.detailLoading; anchors.centerIn: parent; text: qsTr("Loading…").toUpperCase(); color: Theme.muted; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 1.5 }
        Blank { visible: !page.app.detailLoading; icon: "music"; title: qsTr("This collection is empty"); text: page.owned ? qsTr("Drag files here or add songs from any menu.") : "" }
    }
}
