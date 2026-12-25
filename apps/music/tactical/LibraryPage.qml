import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "../Menus.js" as Menus

// The library. First the whole collection: lists, albums and artists under their great titles; then each of its sections, songs as matches of a history.
Item {
    id: page
    required property var app
    property int pad: 36
    property int foot: 100
    readonly property string sec: app.libSection
    readonly property bool songs: ["likes", "local", "history", "top"].includes(sec)
    readonly property bool sifted: songs && sec !== "history" && sec !== "top" || sec === "albums" || sec === "artists"
    readonly property var tabs: [{ id: "all", label: qsTr("Collection") }].concat(Menus.libTabs())
    readonly property var list: app.libTracks || []
    readonly property var blocks: [
        { id: "playlists", kind: "playlist", title: qsTr("Playlists"), items: app.playlists || [] },
        { id: "albums", kind: "album", title: qsTr("Albums"), items: app.libAlbums || [] },
        { id: "artists", kind: "artist", title: qsTr("Artists"), items: app.libArtists || [] }
    ].filter(b => sec === "all" ? b.items.length || b.id === "playlists" : b.id === sec)
    function play(i) { app.playList(list.map(x => x.track || x), i, qsTr("Library"), "lib:" + sec); }
    Component.onCompleted: if (sec === "all") app.loadLibSection(false)

    Flow {
        id: strip
        x: page.pad; y: page.pad < 30 ? 14 : 22; width: parent.width - 2 * page.pad; spacing: 2
        Repeater { model: page.tabs; CutTab { required property var modelData; text: modelData.label; on: page.sec === modelData.id; onClicked: page.app.setLibSection(modelData.id) } }
    }
    TextField {
        id: sift
        visible: page.sifted
        readonly property bool apart: page.width < 760
        x: apart ? page.pad : page.width - page.pad - width; y: strip.y + strip.height + (apart ? 12 : 20); width: apart ? page.width - 2 * page.pad : 240
        z: 2; icon: "search"; hint: qsTr("Filter…"); text: page.app.libQuery
        onTextChanged: if (text !== page.app.libQuery) { page.app.libQuery = text; wait.restart(); }
        onAccepted: { wait.stop(); page.app.loadLibSection(false); }
    }
    Timer { id: wait; interval: 160; onTriggered: page.app.loadLibSection(false) }

    // a great title with how many there are and what can be done
    component Head: Item {
        id: head
        property string title: ""
        property int count: 0
        default property alias tools: extra.data
        height: 58
        Words { id: big; anchors.verticalCenter: parent.verticalCenter; big: true; text: head.title.toUpperCase(); font.pixelSize: head.width < 500 ? 34 : 44 }
        Words { id: many; x: big.width + 10; y: 8; text: head.count > 0 ? head.count.toLocaleString(Qt.locale(), "f", 0) : ""; color: Theme.muted; font.pixelSize: 13; font.weight: Font.Bold }
        Row { id: extra; x: many.x + many.width + 14; anchors.verticalCenter: parent.verticalCenter; spacing: 8 }
    }
    readonly property real under: strip.y + strip.height + (sift.visible && sift.apart ? sift.height + 16 : 10)
    Flickable {
        id: grids
        visible: !page.songs
        y: page.under; width: parent.width; height: parent.height - y
        contentHeight: col.height + page.foot + 40; clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            x: page.pad; width: parent.width - 2 * page.pad; spacing: 26
            Repeater {
                model: page.blocks
                Column {
                    id: block
                    required property var modelData
                    width: col.width; spacing: 10
                    Head {
                        width: parent.width; title: block.modelData.title; count: block.modelData.items.length
                        BigButton { visible: block.modelData.id === "playlists"; small: true; icon: "plus"; text: qsTr("New playlist"); onClicked: page.app.act("createPlaylist") }
                        BigButton { visible: block.modelData.id === "playlists" && page.width >= 620; small: true; icon: "download"; text: qsTr("Import"); onClicked: page.app.chooseImportPlaylist() }
                    }
                    Flow {
                        id: flow
                        // as many as fit, spread from edge to edge
                        readonly property int n: Math.max(2, Math.floor((width + 16) / 192))
                        width: parent.width; spacing: 16
                        Repeater {
                            model: block.modelData.items
                            OfferCard { required property var modelData; app: page.app; item: Object.assign({ kind: block.modelData.kind }, modelData); width: Math.floor((flow.width - 16 * (flow.n - 1)) / flow.n); onPicked: page.app.openCollection(block.modelData.kind, modelData); onPlayPicked: page.app.playCollection(block.modelData.kind, modelData) }
                        }
                    }
                    Words { visible: !block.modelData.items.length; width: parent.width; wrapMode: Text.WordWrap; text: block.modelData.id === "playlists" ? qsTr("Create a playlist mixing local songs, online tracks, radio, or podcasts, or import an M3U or CSV file.") : qsTr("Music you play or save will appear here."); color: Theme.muted; font.pixelSize: 14 }
                }
            }
        }
    }
    ScrollBar { visible: grids.visible && grids.contentHeight > grids.height + 1; target: grids; anchors.right: parent.right; anchors.rightMargin: 3; y: grids.y; height: grids.height - page.foot }
    SongList {
        id: rows
        visible: page.songs
        x: page.pad; y: page.under; width: parent.width - 2 * page.pad; height: parent.height - y; bottomMargin: page.foot + 12
        app: page.app; songs: page.songs ? page.list : []
        onActivated: i => page.play(i)
        header: Item {
            width: rows.width; height: 68
            Head {
                width: parent.width; title: (page.tabs.find(t => t.id === page.sec) || page.tabs[0]).label; count: page.app.libTotal
                BigButton { visible: page.list.length > 0; primary: true; small: true; icon: "play"; text: qsTr("Play all"); onClicked: page.play(0) }
                BigButton { visible: page.sec === "local"; small: true; icon: "refresh"; text: qsTr("Rescan"); onClicked: page.app.act("rescanLocal") }
            }
        }
        footer: Item {
            readonly property bool more: page.list.length < page.app.libTotal
            width: rows.width; height: more ? 66 : 0
            BigButton { visible: parent.more; small: true; anchors.centerIn: parent; enabled: !page.app.libLoading; text: page.app.libLoading ? qsTr("Loading…") : qsTr("Load more (%1 of %2)").arg(page.list.length).arg(page.app.libTotal); onClicked: page.app.loadLibSection(true) }
        }
    }
    ScrollBar { visible: rows.visible && rows.contentHeight > rows.height + 1; target: rows; anchors.right: parent.right; anchors.rightMargin: 3; y: rows.y; height: rows.height - page.foot }
    Item {
        visible: page.songs && !page.app.libLoading && !page.list.length
        anchors { fill: parent; topMargin: page.under + 68; bottomMargin: page.foot }
        Blank {
            icon: "music"
            title: page.sec === "likes" ? qsTr("No liked songs yet") : page.sec === "local" ? qsTr("No music found in your folder") : qsTr("Nothing here yet")
            text: qsTr("Music you play or save will appear here."); action: page.sec === "local" ? qsTr("Open audio file") : ""; onClicked: page.app.chooseFiles()
        }
    }
}
