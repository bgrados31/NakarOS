import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Nacre "Now playing" view: large cover art with floating shadow, colors extracted from cover art
// with guaranteed contrast veil, clickable synced lyrics, reorderable queue, and chapters.
// 0 % CPU when paused or idle.
Item {
    id: page
    required property var app
    readonly property var cur: app.currentTrack
    readonly property bool wide: width >= 880
    readonly property bool low: height < 540
    readonly property bool hasChapters: !!(cur && cur.chapters && cur.chapters.length > 0)
    readonly property real posMs: app.state ? (app.state.posMs || 0) : 0
    readonly property real durMs: app.state ? (app.state.durMs || 0) : 0
    readonly property string panel: app.nowPanel
    readonly property bool covered: !wide && panel !== ""

    readonly property var panelTabs: {
        const t = [
            { id: "lyrics", label: qsTr("Lyrics") },
            { id: "queue", label: qsTr("Queue") }
        ];
        if (hasChapters) t.push({ id: "chapters", label: qsTr("Chapters") });
        return t;
    }

    // Soft contrast veil: cover art colors never reduce text legibility.
    Rectangle {
        anchors.fill: parent
        color: Theme.dark ? Qt.rgba(0, 0, 0, 0.44) : Qt.rgba(1, 1, 1, 0.50)
    }

    // ── main stage: cover art + metadata + progress + transport ──
    Item {
        id: main
        x: Theme.rim
        y: Theme.under
        width: (page.wide && page.panel !== "" ? aside.x : page.width) - 2 * Theme.rim
        height: Math.max(0, page.height - y - Theme.rim)
        readonly property real inner: Math.min(width, 460)

        Column {
            id: stack
            anchors.horizontalCenter: parent.horizontalCenter
            y: Math.max(0, Math.round((parent.height - height) / 2))
            width: main.inner
            spacing: 0

            // Large cover art with soft shadow
            Item {
                id: frame
                readonly property real maxArt: Math.min(main.inner - 24, main.height - deck.height - 24, 380)
                visible: !page.covered && maxArt >= 110
                width: parent.width
                height: visible ? Math.round(maxArt) + 24 : 0

                FloatShadow {
                    x: art.x + 8
                    y: 12
                    width: art.width - 16
                    height: art.height - 8
                }
                CoverArt {
                    id: art
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: Math.round(frame.maxArt)
                    height: width
                    radius: Theme.r(Math.min(32, Math.round(width * 0.08)))
                    pixels: 640
                    app: page.app
                    cover: page.app.currentCoverUrl || (page.cur ? (page.cur.cover || "") : "")
                    seed: page.cur ? (page.cur.title || "") : ""
                    icon: page.cur && page.cur.kind === "radio" ? "wifi"
                        : page.cur && page.cur.kind === "episode" ? "mic"
                        : "music"
                }
            }

            Item {
                visible: page.covered
                width: 1
                height: visible ? Math.max(0, main.height - deck.height) : 0
            }

            // Metadata and controls
            Column {
                id: deck
                width: parent.width
                spacing: 0

                Row {
                    width: parent.width
                    spacing: 8
                    Column {
                        width: parent.width - likeBtn.width - 8
                        spacing: 3
                        Say {
                            width: parent.width
                            title: true
                            size: page.low || page.covered ? 20 : 26
                            text: {
                                if (!page.cur) return qsTr("Nothing playing");
                                return (page.app.state.live && page.app.state.liveTitle) ? page.app.state.liveTitle : (page.cur.title || "");
                            }
                        }
                        Row {
                            width: parent.width
                            spacing: 6
                            Say {
                                id: artistTxt
                                width: Math.min(implicitWidth, parent.width)
                                size: 15
                                color: artistHover.containsMouse ? Theme.accentText : Theme.muted
                                text: page.cur ? (page.cur.artist || Menus.sourceLabel(page.cur.source)) : ""
                                MouseArea {
                                    id: artistHover
                                    anchors.fill: parent
                                    enabled: !!(page.cur && page.cur.artist && page.cur.kind !== "radio")
                                    hoverEnabled: true
                                    cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                    onClicked: page.app.openCollection("artist", { id: page.cur.artistId || "", source: page.cur.source || "local", title: page.cur.artist })
                                }
                            }
                            Say {
                                visible: !!(page.cur && page.cur.album && page.cur.kind !== "radio") && width > 40
                                width: Math.max(0, Math.min(implicitWidth, parent.width - artistTxt.width - 6))
                                size: 15
                                color: albumHover.containsMouse ? Theme.accentText : Theme.muted
                                text: page.cur && page.cur.album ? "·  " + page.cur.album : ""
                                MouseArea {
                                    id: albumHover
                                    anchors.fill: parent
                                    enabled: !!(page.cur && page.cur.albumId)
                                    hoverEnabled: true
                                    cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                    onClicked: page.app.openCollection("album", { id: page.cur.albumId, source: page.cur.source || "local", title: page.cur.album })
                                }
                            }
                        }
                    }
                    RoundButton {
                        id: likeBtn
                        size: 42
                        enabled: !!page.cur
                        icon: page.cur && page.app.isLiked(page.cur.id) ? "heartFill" : "heart"
                        ink: page.cur && page.app.isLiked(page.cur.id) ? Theme.accentText : Theme.cream
                        tip: qsTr("Like · D")
                        onClicked: page.app.toggleLikeCurrent()
                    }
                }

                Item { width: 1; height: page.low ? 8 : 16 }

                Vessel {
                    width: parent.width
                    thick: 8
                    live: false
                    enabled: !!page.app.state.seekable && page.durMs > 0
                    value: page.durMs > 0 ? Math.min(1, page.posMs / page.durMs) : (page.app.state.live ? 1 : 0)
                    step: 0.02
                    onMoved: v => page.app.seek(v * page.durMs)
                }

                Item {
                    width: parent.width
                    height: 20
                    Say {
                        size: 12
                        quiet: true
                        text: page.app.state.live ? qsTr("Live") : Format.clock(page.posMs)
                    }
                    Say {
                        anchors.right: parent.right
                        size: 12
                        quiet: true
                        text: page.durMs > 0 ? "−" + Format.clock(Math.max(0, page.durMs - page.posMs)) : ""
                    }
                }

                Item { width: 1; height: page.low ? 4 : 8 }

                // Transporte principal
                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: page.width < 360 ? 6 : 12
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        size: 40
                        icon: "shuffle"
                        on: !!page.app.state.shuffle
                        tip: qsTr("Shuffle · S")
                        onClicked: page.app.toggleShuffle()
                    }
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        size: 44
                        icon: "prev"
                        enabled: !!page.app.state.canPrev
                        tip: qsTr("Previous · P")
                        onClicked: page.app.prevTrack()
                    }
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        size: page.low ? 54 : 64
                        filled: true
                        icon: page.app.playing ? "pause" : "play"
                        tip: page.app.playing ? qsTr("Pause · Space") : qsTr("Play · Space")
                        onClicked: page.app.togglePlay()
                    }
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        size: 44
                        icon: "next"
                        enabled: !!page.app.state.canNext
                        tip: qsTr("Next · N")
                        onClicked: page.app.nextTrack()
                    }
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        size: 40
                        icon: "repeat"
                        on: page.app.state.repeat !== "off"
                        tip: Menus.repeatLabel(page.app.state.repeat)
                        onClicked: page.app.cycleRepeat()
                    }
                }

                Item { visible: !page.low; width: 1; height: 12 }

                // Bottom row: volume, speed, audio settings, and panel selector when narrow
                Row {
                    visible: !page.low
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: 8

                    RoundButton {
                        size: 36
                        icon: (page.app.audioSettings.muted || (page.app.audioSettings.volume || 0) <= 0.01) ? "mute" : "speaker"
                        tip: qsTr("Mute · M")
                        onClicked: page.app.toggleMute()
                    }
                    Vessel {
                        visible: main.inner >= 300
                        width: 96
                        anchors.verticalCenter: parent.verticalCenter
                        thick: 5
                        live: true
                        value: page.app.audioSettings.muted ? 0 : (page.app.audioSettings.volume || 0)
                        onMoved: v => page.app.setVolume(v)
                    }
                    RoundButton {
                        size: 36
                        label: page.app.rateText(page.app.audioSettings.rate || 1.0)
                        on: Math.abs((page.app.audioSettings.rate || 1.0) - 1.0) > 0.02
                        tip: qsTr("Speed · [ and ]")
                        onClicked: {
                            const r = page.app.audioSettings.rate || 1.0;
                            const next = r >= 1.99 ? 0.75 : r + 0.25;
                            page.app.setRate(next);
                        }
                    }
                    RoundButton {
                        size: 36
                        icon: "sliders"
                        on: !!(page.app.audioSettings.eqEnabled || (page.app.audioSettings.crossfadeMs || 0) > 0)
                        tip: qsTr("Sound & equalizer")
                        onClicked: page.app.openAudioDialog()
                    }
                    RoundButton {
                        visible: !page.wide
                        size: 36
                        icon: page.panel === "" ? "lines" : "close"
                        on: page.panel !== ""
                        tip: page.panel === "" ? qsTr("Show lyrics & queue") : qsTr("Hide panel")
                        onClicked: page.app.nowPanel = page.panel === "" ? "lyrics" : ""
                    }
                }
            }
        }
    }

    // ── right panel (or top on narrow window): Lyrics, Queue, and Chapters ──
    Item {
        id: aside
        visible: page.panel !== "" && height >= 120
        objectName: page.wide ? "panel" : "wide"
        x: page.width - width - Theme.rim
        y: Theme.under
        width: page.wide ? Math.round(Math.min(540, page.width * 0.45)) : page.width - 2 * Theme.rim
        height: page.wide
              ? Math.max(0, page.height - y - Theme.rim)
              : Math.max(0, main.y + main.height - deck.height - y - 16)

        Slab {
            objectName: ""
            anchors.fill: parent
            radius: Theme.r(26)
        }

        // Header with Lyrics / Queue / Chapters tabs
        Item {
            id: asideHead
            x: 16
            y: 12
            width: parent.width - 32
            height: 40

            Segments {
                anchors.verticalCenter: parent.verticalCenter
                options: page.panelTabs
                current: page.panel
                onPicked: id => page.app.nowPanel = id
            }

            Row {
                visible: page.panel === "queue" && (page.app.queue.items || []).length > 0
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                spacing: 4
                RoundButton {
                    size: 32
                    icon: "plus"
                    tip: qsTr("Save queue as playlist")
                    onClicked: page.app.openSaveQueueDialog()
                }
                RoundButton {
                    size: 32
                    icon: "trash"
                    danger: true
                    tip: qsTr("Clear queue")
                    onClicked: page.app.queueClear()
                }
            }
        }

        // 1. Synced lyrics
        LyricsView {
            visible: page.panel === "lyrics"
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: asideHead.bottom
            anchors.bottom: parent.bottom
            anchors.margins: 12
            app: page.app
            large: page.width >= 1200
        }

        // 2. Reorderable playback queue
        Item {
            visible: page.panel === "queue"
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: asideHead.bottom
            anchors.bottom: parent.bottom
            anchors.topMargin: 8
            anchors.bottomMargin: 8

            ListView {
                id: queueList
                anchors.fill: parent
                clip: true
                model: page.app.queue.items || []
                boundsBehavior: Flickable.StopAtBounds
                delegate: TrackRow {
                    required property var modelData
                    required property int index
                    width: queueList.width
                    app: page.app
                    track: modelData
                    index: index
                    showCover: true
                    showSource: true
                    movable: true
                    moveCount: (page.app.queue.items || []).length
                    menuCtx: ({ queueIndex: index })
                    onActivated: page.app.playQueueIndex(index)
                    onMoved: (a, b) => page.app.queueMove(a, b)
                }
            }
            ScrollBar {
                target: queueList
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.bottom: parent.bottom
            }
            Say {
                visible: !(page.app.queue.items || []).length
                anchors.centerIn: parent
                quiet: true
                text: qsTr("Queue is empty")
            }
        }

        // 3. Chapters (podcasts / long tracks)
        Item {
            visible: page.panel === "chapters"
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: asideHead.bottom
            anchors.bottom: parent.bottom
            anchors.margins: 12

            ListView {
                id: chapList
                anchors.fill: parent
                clip: true
                spacing: 4
                model: page.cur && page.cur.chapters ? page.cur.chapters : []
                boundsBehavior: Flickable.StopAtBounds
                delegate: Item {
                    id: chapRow
                    required property var modelData
                    required property int index
                    readonly property bool active: page.posMs >= (modelData.startMs || 0)
                        && (index + 1 >= chapList.count || page.posMs < (page.cur.chapters[index + 1].startMs || 0))
                    width: chapList.width
                    height: 48
                    Rectangle {
                        anchors.fill: parent
                        radius: Theme.r(12)
                        color: chapRow.active ? Theme.fade(Theme.accentText, 0.16)
                             : chapHov.containsMouse ? Theme.creamA(0.06) : "transparent"
                    }
                    MouseArea {
                        id: chapHov
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: page.app.seek(chapRow.modelData.startMs || 0)
                    }
                    Say {
                        x: 12
                        width: 58
                        anchors.verticalCenter: parent.verticalCenter
                        size: 12
                        quiet: !chapRow.active
                        color: chapRow.active ? Theme.accentText : Theme.muted
                        text: Format.clock(chapRow.modelData.startMs || 0)
                    }
                    Say {
                        x: 76
                        width: parent.width - 88
                        anchors.verticalCenter: parent.verticalCenter
                        size: 14
                        strong: chapRow.active ? 660 : 500
                        color: chapRow.active ? Theme.accentText : Theme.cream
                        text: chapRow.modelData.title || ""
                    }
                }
            }
        }
    }
}
