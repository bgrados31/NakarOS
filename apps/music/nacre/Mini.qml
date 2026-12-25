import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Automatic mini mode for small windows (300×560 or 700×260): clean, unclipped, high contrast.
Item {
    id: mini
    required property var app
    readonly property var cur: app.currentTrack
    readonly property bool horizontal: width > height * 1.35
    readonly property real posMs: app.state ? (app.state.posMs || 0) : 0
    readonly property real durMs: app.state ? (app.state.durMs || 0) : 0

    Rectangle {
        anchors.fill: parent
        color: Theme.dark ? Qt.rgba(0, 0, 0, 0.42) : Qt.rgba(1, 1, 1, 0.48)
    }

    // ── horizontal layout (e.g. 700×260) ──
    Item {
        visible: mini.horizontal
        x: Theme.rim
        y: Theme.under
        width: parent.width - 2 * Theme.rim
        height: Math.max(0, parent.height - y - Theme.rim)

        CoverArt {
            id: hArt
            readonly property real side: Math.max(72, Math.min(parent.height - 8, 168))
            anchors.verticalCenter: parent.verticalCenter
            width: Math.round(side)
            height: width
            radius: Theme.r(18)
            pixels: 360
            app: mini.app
            cover: mini.app.currentCoverUrl || (mini.cur ? (mini.cur.cover || "") : "")
            seed: mini.cur ? (mini.cur.title || "") : ""
            icon: mini.cur && mini.cur.kind === "radio" ? "wifi" : "music"
        }

        Column {
            anchors.left: hArt.right
            anchors.leftMargin: 16
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: 8

            Row {
                width: parent.width
                spacing: 8
                Column {
                    width: parent.width - hLike.width - 8
                    spacing: 2
                    Say { width: parent.width; title: true; size: 19; text: mini.cur ? (mini.cur.title || "") : qsTr("Nothing playing") }
                    Say { width: parent.width; quiet: true; size: 13; text: mini.cur ? (mini.cur.artist || Menus.sourceLabel(mini.cur.source)) : qsTr("Pick a song to start") }
                }
                RoundButton {
                    id: hLike
                    size: 36
                    enabled: !!mini.cur
                    icon: mini.cur && mini.app.isLiked(mini.cur.id) ? "heartFill" : "heart"
                    ink: mini.cur && mini.app.isLiked(mini.cur.id) ? Theme.accentText : Theme.muted
                    onClicked: mini.app.toggleLikeCurrent()
                }
            }

            Vessel {
                width: parent.width
                thick: 6
                live: false
                enabled: !!mini.app.state.seekable && mini.durMs > 0
                value: mini.durMs > 0 ? Math.min(1, mini.posMs / mini.durMs) : (mini.app.state.live ? 1 : 0)
                onMoved: v => mini.app.seek(v * mini.durMs)
            }

            Row {
                spacing: 8
                RoundButton { size: 36; icon: "prev"; enabled: !!mini.app.state.canPrev; onClicked: mini.app.prevTrack() }
                RoundButton { size: 42; filled: true; icon: mini.app.playing ? "pause" : "play"; onClicked: mini.app.togglePlay() }
                RoundButton { size: 36; icon: "next"; enabled: !!mini.app.state.canNext; onClicked: mini.app.nextTrack() }
                Item { width: 8; height: 1 }
                Say { anchors.verticalCenter: parent.verticalCenter; size: 12; quiet: true; text: mini.app.state.live ? qsTr("Live") : Format.clock(mini.posMs) + (mini.durMs > 0 ? " / " + Format.clock(mini.durMs) : "") }
            }
        }
    }

    // ── vertical layout (e.g. 300×560) ──
    Column {
        visible: !mini.horizontal
        x: Theme.rim
        y: Theme.under
        width: parent.width - 2 * Theme.rim
        spacing: 12

        CoverArt {
            readonly property real side: Math.max(96, Math.min(parent.width - 16, mini.height - Theme.under - 220, 240))
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.round(side)
            height: width
            radius: Theme.r(22)
            pixels: 480
            app: mini.app
            cover: mini.app.currentCoverUrl || (mini.cur ? (mini.cur.cover || "") : "")
            seed: mini.cur ? (mini.cur.title || "") : ""
            icon: mini.cur && mini.cur.kind === "radio" ? "wifi" : "music"
        }

        Column {
            width: parent.width
            spacing: 2
            Say { width: parent.width; title: true; size: 19; horizontalAlignment: Text.AlignHCenter; text: mini.cur ? (mini.cur.title || "") : qsTr("Nothing playing") }
            Say { width: parent.width; quiet: true; size: 13; horizontalAlignment: Text.AlignHCenter; text: mini.cur ? (mini.cur.artist || Menus.sourceLabel(mini.cur.source)) : "" }
        }

        Vessel {
            width: parent.width
            thick: 6
            live: false
            enabled: !!mini.app.state.seekable && mini.durMs > 0
            value: mini.durMs > 0 ? Math.min(1, mini.posMs / mini.durMs) : (mini.app.state.live ? 1 : 0)
            onMoved: v => mini.app.seek(v * mini.durMs)
        }

        Item {
            width: parent.width
            height: 16
            Say { size: 11; quiet: true; text: mini.app.state.live ? qsTr("Live") : Format.clock(mini.posMs) }
            Say { anchors.right: parent.right; size: 11; quiet: true; text: mini.durMs > 0 ? Format.clock(mini.durMs) : "" }
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 8
            RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 38; icon: "prev"; enabled: !!mini.app.state.canPrev; onClicked: mini.app.prevTrack() }
            RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 52; filled: true; icon: mini.app.playing ? "pause" : "play"; onClicked: mini.app.togglePlay() }
            RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 38; icon: "next"; enabled: !!mini.app.state.canNext; onClicked: mini.app.nextTrack() }
        }
    }
}
