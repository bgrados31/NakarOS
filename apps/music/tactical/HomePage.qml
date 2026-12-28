import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Home: a banner with what plays (or the first list), and under it, in rows of offers, everything the round face has too.
Flickable {
    id: page
    required property var app
    property int pad: 36
    property int foot: 100
    signal queueAsked()
    readonly property var home: app.homeData || ({})
    readonly property var song: app.currentTrack
    readonly property var star: song || (app.playlists || [])[0] || (home.mixes || [])[0] || null
    readonly property var failed: app.sourceFailures()
    readonly property var artists: { const seen = {}; return (home.followedArtists || []).concat(home.localArtists || []).filter(a => { const k = (a.title || a.id || "").toLowerCase(), first = k && !seen[k]; seen[k] = true; return first; }).slice(0, 16); }
    readonly property var rows: [
        { id: "lists", title: qsTr("Your playlists"), items: app.playlists || [], action: qsTr("View all") },
        { id: "mixes", title: qsTr("Daily mixes"), items: home.mixes || [] },
        { id: "podcasts", title: qsTr("Continue your podcasts"), items: (home.continuePodcasts || []).map(x => x.track || x) },
        { id: "episodes", title: qsTr("New episodes"), items: home.newEpisodes || [] },
        { id: "radios", title: qsTr("Radio"), items: home.radios || [], action: qsTr("Browse") },
        { id: "added", title: qsTr("Recently added"), items: home.recentlyAdded || [], action: qsTr("Play all") },
        { id: "artists", title: qsTr("Your artists"), items: artists, action: qsTr("View all") },
        { id: "forgotten", title: qsTr("Haven't played in a while"), items: home.forgotten || [], action: qsTr("Play all") }
    ].filter(r => r.items.length)
    function pick(row, item, i, play) {
        if (row.id === "added" || row.id === "forgotten") app.playList(row.items, i, row.title, "home:" + row.id);
        else if (["podcasts", "episodes", "radios"].includes(row.id)) app.playTrack(item, item.album || item.title, item.podcastId || item.id);
        else if (play) app.playCollection(row.id === "artists" ? "artist" : "playlist", item);
        else app.openCollection(row.id === "artists" ? "artist" : "playlist", item);
    }
    function all(row) {
        if (row.id === "radios") app.go("radios");
        else if (row.id === "lists" || row.id === "artists") { app.go("library"); app.setLibSection(row.id === "lists" ? "playlists" : "artists"); }
        else app.playList(row.items, 0, row.title, "home:" + row.id);
    }
    contentHeight: col.y + col.height + foot + 40; boundsBehavior: Flickable.StopAtBounds; clip: true
    Column {
        id: col
        x: page.pad; y: page.pad < 30 ? 16 : 26; width: page.width - 2 * page.pad; spacing: 30
        Notice {
            visible: page.app.offline || page.failed.length > 0
            icon: page.app.offline ? "wifiOff" : "info"; ink: Theme.gold
            title: page.app.offline ? qsTr("No internet connection") : qsTr("Some sources aren't responding")
            text: page.app.offline ? qsTr("You can keep listening to your device's music and saved playlists.") : page.failed.map(f => f.name + ": " + f.detail).join(" · ")
            action: page.app.offline ? qsTr("Go to device music") : qsTr("Retry")
            onClicked: if (page.app.offline) { page.app.go("library"); page.app.setLibSection("local"); } else page.app.loadHome()
        }
        Item {
            id: banner
            readonly property bool art: width >= 560
            readonly property real side: Math.min(270, width * 0.36)
            readonly property bool now: !!page.song
            readonly property string cover: now ? page.app.currentCoverUrl || page.song.cover || "" : page.star ? page.star.cover || "" : ""
            visible: !!page.star
            width: parent.width; height: art ? Math.max(side + 70, Math.min(340, words.height + 80)) : words.height + 64; clip: true
            Rectangle { anchors.fill: parent; color: Theme.ink }
            CoverArt { width: parent.width; height: width; anchors.verticalCenter: parent.verticalCenter; opacity: 0.35; app: page.app; pixels: 900; cover: banner.cover; seed: page.star ? page.star.title || "" : ""; icon: "mark" }
            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: Theme.navA(0.98) }
                    GradientStop { position: 0.55; color: Theme.navA(0.8) }
                    GradientStop { position: 1; color: Theme.navA(0.2) }
                }
            }
            Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.12) }
            Rectangle { width: 4; height: parent.height; color: Theme.red }
            CoverArt {
                visible: banner.art
                anchors { right: parent.right; rightMargin: page.width < 1000 ? 24 : 40; verticalCenter: parent.verticalCenter }
                width: banner.side; height: width; app: page.app; pixels: 600; cover: banner.cover; seed: page.star ? page.star.title || "" : ""
                Rectangle { anchors.fill: parent; anchors.margins: -3; color: "transparent"; border.width: 2; border.color: Theme.creamA(0.6) }
                MouseArea { anchors.fill: parent; enabled: banner.now; cursorShape: Qt.PointingHandCursor; onClicked: page.app.nowPlaying = true }
            }
            Column {
                id: words
                x: page.pad < 30 ? 22 : 44; anchors.verticalCenter: parent.verticalCenter; spacing: 6
                width: parent.width - x - (banner.art ? banner.side + 80 : 22)
                Row {
                    spacing: 10
                    Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; rotation: 45; color: what.color }
                    Words { id: what; text: (!banner.now ? qsTr("Featured playlist") : page.app.playing ? qsTr("Now playing") : qsTr("Paused")).toUpperCase(); color: banner.now ? Theme.teal : Theme.red; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 2.5 }
                }
                Words { width: parent.width; big: true; wrapMode: Text.Wrap; maximumLineCount: 2; lineHeight: 0.85; text: page.star ? (page.star.title || "").toUpperCase() : ""; font.pixelSize: banner.width < 700 ? 52 : 78 }
                Words { width: parent.width; text: page.star ? (page.star.artist || page.star.subtitle || "").toUpperCase() : ""; color: Theme.creamA(0.75); font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: 1.5 }
                Item { width: 1; height: 14 }
                Flow {
                    width: parent.width; spacing: 12
                    BigButton { primary: true; text: !banner.now ? qsTr("Play") : page.app.playing ? qsTr("Pause", "noun") : qsTr("Resume"); onClicked: banner.now ? page.app.togglePlay() : page.app.playCollection("playlist", page.star) }
                    BigButton { text: banner.now ? qsTr("View queue") : qsTr("View playlist"); onClicked: banner.now ? page.queueAsked() : page.app.openCollection("playlist", page.star) }
                }
            }
        }
        Repeater {
            model: page.rows
            OfferRow { id: line; required property var modelData; width: col.width; app: page.app; title: modelData.title; items: modelData.items; action: modelData.action || ""; onPicked: (it, i) => page.pick(modelData, it, i, false); onPlayPicked: (it, i) => page.pick(modelData, it, i, true); onActed: page.all(modelData) }
        }
        Item {
            visible: page.app.homeLoaded && !page.app.homeSearching && !page.star && !page.rows.length
            width: parent.width; height: 300
            Blank { icon: "music"; title: qsTr("Your music starts here"); text: qsTr("Search for a song, tune into a radio station, or open files from your device."); action: qsTr("Open audio file"); onClicked: page.app.chooseFiles() }
        }
    }
    ScrollBar { parent: page; target: page; anchors.right: parent.right; anchors.rightMargin: 3; height: page.height - page.foot }
}
