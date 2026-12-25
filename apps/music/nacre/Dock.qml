import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Floating bottom playback island: compact, aligned edge to edge, and opens "Now playing" on click.
Item {
    id: dock
    required property var app
    required property Item behind
    property real bottomOffset: 0

    readonly property var cur: app.currentTrack
    readonly property bool shown: !!cur
    readonly property bool wide: width >= 860
    readonly property bool tight: width < 560
    readonly property real posMs: app.state ? (app.state.posMs || 0) : 0
    readonly property real durMs: app.state ? (app.state.durMs || 0) : 0

    visible: shown
    x: Theme.rim
    width: parent.width - 2 * Theme.rim
    height: tight ? 68 : 76
    y: parent.height - height - Theme.rim - bottomOffset

    Glass {
        anchors.fill: parent
        radius: Theme.r(24)
        behind: dock.behind
    }
    // Heavy veil to guarantee >= 4.5:1 contrast even with vivid cover art behind.
    Rectangle {
        anchors.fill: parent
        radius: Theme.r(24)
        color: Theme.fade(Theme.panel, Theme.dark ? 0.88 : 0.90)
        border.width: 1
        border.color: Theme.creamA(Theme.dark ? 0.10 : 0.08)
    }

    // ── left: cover art + title/artist + like ──
    Item {
        id: leftZone
        x: 12
        anchors.verticalCenter: parent.verticalCenter
        width: dock.tight ? parent.width - ctrlRow.width - 32 : Math.min(310, Math.floor(parent.width * 0.32))
        height: 48

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: dock.app.nowPlaying = true
        }

        CoverArt {
            id: thumb
            width: 48
            height: 48
            radius: Theme.r(12)
            pixels: 144
            app: dock.app
            cover: dock.app.currentCoverUrl || (dock.cur ? (dock.cur.cover || "") : "")
            seed: dock.cur ? (dock.cur.title || "") : ""
            icon: dock.cur && dock.cur.kind === "radio" ? "wifi" : "music"
        }

        Column {
            anchors.left: thumb.right
            anchors.leftMargin: 12
            anchors.right: likeBtn.visible ? likeBtn.left : parent.right
            anchors.rightMargin: 4
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Say {
                width: parent.width
                size: 14
                strong: 660
                text: {
                    if (!dock.cur) return "";
                    return (dock.app.state.live && dock.app.state.liveTitle) ? dock.app.state.liveTitle : (dock.cur.title || "");
                }
            }
            Say {
                width: parent.width
                size: 12
                quiet: true
                text: dock.cur ? (dock.cur.artist || Menus.sourceLabel(dock.cur.source)) : ""
            }
        }

        RoundButton {
            id: likeBtn
            visible: !dock.tight && !!dock.cur
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            size: 36
            icon: dock.app.isLiked(dock.cur ? dock.cur.id : "") ? "heartFill" : "heart"
            ink: dock.app.isLiked(dock.cur ? dock.cur.id : "") ? Theme.accentText : Theme.muted
            tip: qsTr("Like · D")
            onClicked: dock.app.toggleLikeCurrent()
        }
    }

    // ── center: controls and progress bar ──
    Column {
        id: centerZone
        visible: !dock.tight
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(460, Math.max(200, parent.width - leftZone.width - rightZone.width - 56))
        spacing: 2

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 4
            RoundButton {
                visible: dock.wide
                size: 32
                icon: "shuffle"
                on: !!dock.app.state.shuffle
                tip: qsTr("Shuffle · S")
                onClicked: dock.app.toggleShuffle()
            }
            RoundButton {
                size: 34
                icon: "prev"
                enabled: !!dock.app.state.canPrev
                tip: qsTr("Previous · P")
                onClicked: dock.app.prevTrack()
            }
            RoundButton {
                size: 40
                filled: true
                icon: dock.app.playing ? "pause" : "play"
                tip: dock.app.playing ? qsTr("Pause · Space") : qsTr("Play · Space")
                onClicked: dock.app.togglePlay()
            }
            RoundButton {
                size: 34
                icon: "next"
                enabled: !!dock.app.state.canNext
                tip: qsTr("Next · N")
                onClicked: dock.app.nextTrack()
            }
            RoundButton {
                visible: dock.wide
                size: 32
                icon: "repeat"
                on: dock.app.state.repeat !== "off"
                tip: Menus.repeatLabel(dock.app.state.repeat)
                onClicked: dock.app.cycleRepeat()
            }
        }

        Row {
            width: parent.width
            spacing: 8
            Say {
                width: 38
                anchors.verticalCenter: parent.verticalCenter
                size: 11
                quiet: true
                horizontalAlignment: Text.AlignRight
                text: dock.app.state.live ? qsTr("LIVE") : Format.clock(dock.posMs)
            }
            Vessel {
                width: parent.width - 92
                anchors.verticalCenter: parent.verticalCenter
                thick: 5
                live: false
                enabled: !!dock.app.state.seekable && dock.durMs > 0
                value: dock.durMs > 0 ? Math.min(1, dock.posMs / dock.durMs) : (dock.app.state.live ? 1 : 0)
                step: 0.02
                onMoved: v => dock.app.seek(v * dock.durMs)
            }
            Say {
                width: 38
                anchors.verticalCenter: parent.verticalCenter
                size: 11
                quiet: true
                text: dock.durMs > 0 ? Format.clock(dock.durMs) : ""
            }
        }
    }

    // Compact controls in narrow window
    Row {
        id: ctrlRow
        visible: dock.tight
        anchors.right: parent.right
        anchors.rightMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        RoundButton {
            size: 38
            filled: true
            icon: dock.app.playing ? "pause" : "play"
            tip: dock.app.playing ? qsTr("Pause", "noun") : qsTr("Play")
            onClicked: dock.app.togglePlay()
        }
        RoundButton {
            size: 34
            icon: "next"
            enabled: !!dock.app.state.canNext
            tip: qsTr("Next")
            onClicked: dock.app.nextTrack()
        }
        RoundButton {
            size: 34
            icon: "up"
            tip: qsTr("Expand")
            onClicked: dock.app.nowPlaying = true
        }
    }

    // ── right: volume + queue + lyrics + expand ──
    Row {
        id: rightZone
        visible: !dock.tight
        anchors.right: parent.right
        anchors.rightMargin: 12
        anchors.verticalCenter: parent.verticalCenter
        spacing: 4

        RoundButton {
            size: 34
            icon: (dock.app.audioSettings.muted || (dock.app.audioSettings.volume || 0) <= 0.01) ? "mute" : "speaker"
            tip: qsTr("Mute · M")
            onClicked: dock.app.toggleMute()
        }
        Vessel {
            visible: dock.width >= 1060
            width: 84
            anchors.verticalCenter: parent.verticalCenter
            thick: 5
            live: true
            value: dock.app.audioSettings.muted ? 0 : (dock.app.audioSettings.volume || 0)
            onMoved: v => dock.app.setVolume(v)
        }
        RoundButton {
            size: 34
            icon: "lines"
            tip: qsTr("Lyrics")
            onClicked: { dock.app.nowPanel = "lyrics"; dock.app.nowPlaying = true; }
        }
        RoundButton {
            size: 34
            icon: "playlist"
            tip: qsTr("Play queue")
            onClicked: { dock.app.nowPanel = "queue"; dock.app.nowPlaying = true; }
        }
        RoundButton {
            size: 34
            icon: "full"
            tip: qsTr("Expand")
            onClicked: dock.app.nowPlaying = true
        }
    }
}
