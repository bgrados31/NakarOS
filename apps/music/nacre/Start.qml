import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Music Home: continue listening, daily mixes, new podcast episodes, radios, and memories.
// No empty or stretched cards: each block only appears if it has real content.
Page {
    id: page
    required property var app
    readonly property var home: app.homeData || ({})
    readonly property var cur: app.currentTrack
    readonly property var mixes: home.mixes || []
    readonly property var continuePods: home.continuePodcasts || []
    readonly property var newEps: home.newEpisodes || []
    readonly property var radios: home.radios || []
    readonly property var forgotten: home.forgotten || []
    readonly property var recent: home.recent || []
    readonly property var recentlyAdded: home.recentlyAdded || []
    readonly property var homeArtists: {
        const seen = {};
        const out = [];
        const add = list => {
            (list || []).forEach(a => {
                const k = (a.title || a.id || "").toLowerCase();
                if (k && !seen[k]) { seen[k] = true; out.push(a); }
            });
        };
        add(home.followedArtists);
        add(home.localArtists);
        return out.slice(0, 8);
    }
    readonly property var failures: app.sourceFailures()
    readonly property var upNext: {
        const items = (app.queue && app.queue.items) ? app.queue.items : [];
        const ci = app.state ? app.state.currentIndex : -1;
        if (ci < 0 || ci + 1 >= items.length) return [];
        return items.slice(ci + 1, ci + 4);
    }
    readonly property bool completelyEmpty: app.homeLoaded && !app.homeSearching && !cur && !mixes.length && !continuePods.length && !newEps.length && !radios.length && !forgotten.length && !recent.length && !recentlyAdded.length && !homeArtists.length

    // ── subtle notice when offline or a source fails ──
    Notice {
        visible: page.app.offline || page.failures.length > 0
        objectName: "wide"
        width: parent.width
        icon: page.app.offline ? "wifiOff" : "info"
        ink: page.app.offline ? Theme.gold : Theme.accentText
        title: page.app.offline ? qsTr("No internet connection") : qsTr("Some sources aren't responding")
        text: page.app.offline
            ? qsTr("You can keep listening to your device's music and saved playlists.")
            : page.failures.map(f => f.name + ": " + f.detail).join(" · ")
        action: page.app.offline ? qsTr("Go to device music") : qsTr("Retry")
        onClicked: {
            if (page.app.offline) {
                page.app.go("library");
                page.app.setLibSection("local");
            } else {
                page.app.loadHome();
            }
        }
    }

    // ── continue listening: on wide windows the right side shows the queue or useful actions (never empty) ──
    Item {
        id: hero
        visible: !!page.cur
        objectName: "wide"
        width: parent.width
        height: heroWide ? 188 : 164
        readonly property bool heroWide: width >= 880
        readonly property real posMs: page.app.state ? (page.app.state.posMs || 0) : 0
        readonly property real durMs: page.app.state ? (page.app.state.durMs || 0) : 0

        Slab {
            objectName: ""
            anchors.fill: parent
            radius: Theme.r(26)
            hot: heroHover.containsMouse
        }

        MouseArea {
            id: heroHover
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: page.app.nowPlaying = true
        }

        CoverArt {
            id: heroArt
            x: 18
            anchors.verticalCenter: parent.verticalCenter
            width: hero.height - 36
            height: width
            radius: Theme.r(18)
            pixels: 320
            app: page.app
            cover: page.app.currentCoverUrl || (page.cur ? (page.cur.cover || "") : "")
            seed: page.cur ? (page.cur.title || "") : ""
            icon: page.cur && page.cur.kind === "radio" ? "wifi" : "music"
        }

        Column {
            x: heroArt.x + heroArt.width + 20
            anchors.verticalCenter: parent.verticalCenter
            width: (hero.heroWide ? nextCol.x - 24 : parent.width - 20) - x
            spacing: 8

            Say {
                size: 12
                strong: 640
                color: Theme.accentText
                text: page.app.playing ? qsTr("Now playing") : qsTr("Continue listening")
            }
            Column {
                width: parent.width
                spacing: 2
                Say {
                    width: parent.width
                    title: true
                    size: 22
                    text: page.cur ? (page.cur.title || "") : ""
                }
                Say {
                    width: parent.width
                    quiet: true
                    size: 14
                    text: page.cur ? [page.cur.artist, page.cur.album].filter(s => s).join(" · ") : ""
                }
            }
            Fill {
                visible: hero.durMs > 0
                width: Math.min(parent.width, 320)
                level: hero.durMs > 0 ? Math.min(1, hero.posMs / hero.durMs) : 0
            }
            Row {
                spacing: 8
                RoundButton {
                    size: 38
                    filled: true
                    icon: page.app.playing ? "pause" : "play"
                    label: page.app.playing ? qsTr("Pause") : qsTr("Resume")
                    onClicked: page.app.togglePlay()
                }
                RoundButton {
                    size: 38
                    soft: true
                    icon: "full"
                    label: qsTr("Expand")
                    onClicked: page.app.nowPlaying = true
                }
            }
        }

        // On wide windows, the right side shows "Up next" or, if only one track is in the queue, quick actions
        Column {
            id: nextCol
            visible: hero.heroWide
            anchors.right: parent.right
            anchors.rightMargin: 20
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(340, Math.floor(parent.width * 0.34))
            spacing: 6

            Say {
                size: 12
                quiet: true
                strong: 640
                text: page.upNext.length > 0 ? qsTr("Up next in queue") : qsTr("With this song")
            }
            Repeater {
                model: page.upNext.length > 0 ? page.upNext : []
                Item {
                    id: nRow
                    required property var modelData
                    required property int index
                    width: parent.width
                    height: 36
                    Rectangle {
                        anchors.fill: parent
                        radius: Theme.r(10)
                        color: nHov.containsMouse ? Theme.creamA(0.06) : "transparent"
                    }
                    MouseArea {
                        id: nHov
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: page.app.playQueueIndex((page.app.state.currentIndex || 0) + 1 + nRow.index)
                    }
                    CoverArt {
                        x: 4
                        anchors.verticalCenter: parent.verticalCenter
                        width: 28
                        height: 28
                        radius: Theme.r(7)
                        pixels: 80
                        app: page.app
                        cover: nRow.modelData.cover || ""
                        seed: nRow.modelData.title || ""
                    }
                    Column {
                        x: 40
                        width: parent.width - 48
                        anchors.verticalCenter: parent.verticalCenter
                        Say { width: parent.width; size: 13; strong: 560; text: nRow.modelData.title || "" }
                        Say { width: parent.width; size: 11; quiet: true; text: nRow.modelData.artist || "" }
                    }
                }
            }
            // With only one track in the queue: useful actions aligned in the same slot
            Repeater {
                model: page.upNext.length === 0 ? [
                    { id: "radio", icon: "wifi", title: qsTr("Start similar radio"), sub: qsTr("Build an automatic queue from this song") },
                    { id: "lyrics", icon: "lines", title: qsTr("View lyrics"), sub: qsTr("Follow the song line by line") },
                    { id: "sound", icon: "sliders", title: qsTr("Sound & equalizer"), sub: qsTr("Adjust bands, crossfade, and audio output") }
                ] : []
                Item {
                    id: qRow
                    required property var modelData
                    width: parent.width
                    height: 38
                    Rectangle {
                        anchors.fill: parent
                        radius: Theme.r(10)
                        color: qHov.containsMouse ? Theme.creamA(0.06) : "transparent"
                    }
                    MouseArea {
                        id: qHov
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (qRow.modelData.id === "radio") page.app.playRadioSeed(page.cur);
                            else if (qRow.modelData.id === "lyrics") { page.app.nowPanel = "lyrics"; page.app.nowPlaying = true; }
                            else page.app.openAudioDialog();
                        }
                    }
                    Rectangle {
                        x: 4
                        anchors.verticalCenter: parent.verticalCenter
                        width: 28
                        height: 28
                        radius: Theme.r(8)
                        color: Theme.creamA(0.08)
                        VIcon { anchors.centerIn: parent; name: qRow.modelData.icon; size: 15; color: Theme.accentText }
                    }
                    Column {
                        x: 40
                        width: parent.width - 48
                        anchors.verticalCenter: parent.verticalCenter
                        Say { width: parent.width; size: 13; strong: 560; text: qRow.modelData.title }
                        Say { width: parent.width; size: 11; quiet: true; text: qRow.modelData.sub }
                    }
                }
            }
        }
    }

    // ── daily mixes (built on your computer) ──
    Column {
        visible: page.mixes.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Daily mixes")
            count: qsTr("Made on your device")
        }
        CardGrid {
            app: page.app
            items: page.mixes
            want: 196
            onPicked: item => page.app.openCollection("playlist", item)
            onPlayPicked: item => page.app.openCollection("playlist", item)
        }
    }

    // ── podcasts in progress ──
    Column {
        visible: page.continuePods.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Continue your podcasts")
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: podListCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: podListCol
                x: 0
                y: 8
                width: parent.width
                Repeater {
                    model: page.continuePods.slice(0, 5)
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData.track
                        index: index
                        showCover: true
                        onActivated: page.app.playTrack(modelData.track, modelData.track.album || modelData.track.title, modelData.track.podcastId || modelData.track.id)
                    }
                }
            }
        }
    }

    // ── new podcast episodes ──
    Column {
        visible: page.newEps.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("New episodes")
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: newEpCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: newEpCol
                y: 8
                width: parent.width
                Repeater {
                    model: page.newEps.slice(0, 6)
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: true
                        onActivated: page.app.playTrack(modelData, modelData.album || modelData.title, modelData.podcastId || modelData.id)
                    }
                }
            }
        }
    }

    // ── radios ──
    Column {
        visible: page.radios.length > 0 || page.app.homeSearching
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Radio")
            tools: RoundButton {
                size: 32
                label: qsTr("Browse")
                onClicked: page.app.go("radios")
            }
        }
        CardGrid {
            app: page.app
            items: page.radios.slice(0, 8)
            want: 176
            onPicked: item => page.app.playTrack(item, item.title, item.id)
            onPlayPicked: item => page.app.playTrack(item, item.title, item.id)
        }
        // their place, while they arrive
        Item {
            id: places
            visible: !page.radios.length
            width: parent.width; height: cols.tall(8, cols.w + 42)
            Columns { id: cols; width: places.width; want: 176; least: 2 }
            Repeater { model: places.visible ? 8 : 0; Slab { required property int index; x: cols.cellX(index); y: cols.cellY(index, cols.w + 42); width: cols.w; height: cols.w + 42; radius: Theme.r(20) } }
        }
    }

    // ── recently added ──
    Column {
        visible: page.recentlyAdded.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Recently added")
            tools: RoundButton {
                size: 32
                icon: "play"
                label: qsTr("Play all")
                onClicked: page.app.playList(page.recentlyAdded, 0, qsTr("Recently added"), "home:added")
            }
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: addedCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: addedCol
                y: 8
                width: parent.width
                Repeater {
                    model: page.recentlyAdded.slice(0, 6)
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: true
                        onActivated: page.app.playList(page.recentlyAdded, index, qsTr("Recently added"), "home:added")
                    }
                }
            }
        }
    }

    // ── tus artistas ──
    Column {
        visible: page.homeArtists.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Your artists")
            tools: RoundButton {
                size: 32
                label: qsTr("View all")
                onClicked: { page.app.go("library"); page.app.setLibSection("artists"); }
            }
        }
        CardGrid {
            app: page.app
            items: page.homeArtists
            want: 164
            onPicked: item => page.app.openCollection("artist", item)
            onPlayPicked: item => page.app.openCollection("artist", item)
        }
    }

    // ── not played in a while ──
    Column {
        visible: page.forgotten.length > 0
        width: parent.width
        spacing: 12
        SectionHead {
            width: parent.width
            text: qsTr("Haven't played in a while")
            tools: RoundButton {
                size: 32
                icon: "play"
                label: qsTr("Play all")
                onClicked: page.app.playList(page.forgotten, 0, qsTr("Haven't played in a while"), "home:forgotten")
            }
        }
        Item {
            objectName: "wide"
            width: parent.width
            height: forgCol.implicitHeight + 16
            Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(24) }
            Column {
                id: forgCol
                y: 8
                width: parent.width
                Repeater {
                    model: page.forgotten.slice(0, 6)
                    TrackRow {
                        required property var modelData
                        required property int index
                        app: page.app
                        track: modelData
                        index: index
                        showCover: true
                        showSource: true
                        onActivated: page.app.playList(page.forgotten, index, qsTr("Haven't played in a while"), "home:forgotten")
                    }
                }
            }
        }
    }

    // ── initial empty state ──
    Item {
        visible: page.completelyEmpty
        width: parent.width
        height: 320
        Blank {
            icon: "music"
            title: qsTr("Your music starts here")
            text: qsTr("Search songs online, tune in to radio, add a podcast, or open files from your device.")
            action: qsTr("Open audio file")
            onClicked: page.app.chooseFiles()
        }
    }
}
