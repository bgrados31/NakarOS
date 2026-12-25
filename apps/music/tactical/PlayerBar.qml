import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// The player, always below and always in one row: the song at the left, the controls and its line in the middle and the tools at the right.
// Where it does not fit it is drawn smaller, never in more rows.
Item {
    id: player
    required property var app
    required property Item behind
    required property Item overlay
    property string panel: ""
    signal panelPicked(string id)
    readonly property var song: app.currentTrack
    readonly property var st: app.state
    height: Math.round(100 * row.k)
    Frost { anchors.fill: parent; behind: Theme.plain ? null : player.behind; at: Qt.point(player.x, player.y); veil: 0.3 }
    Rectangle { anchors.fill: parent; color: Theme.navA(Theme.plain ? 1 : 0.84) }
    Rectangle { width: parent.width; height: 1; color: Theme.creamA(0.12) }
    MouseArea { anchors.fill: parent }

    Item {
        id: row
        readonly property real k: Math.min(1, player.width / 760)
        width: player.width / k; height: 100; scale: k; transformOrigin: Item.TopLeft
        Item {
            id: mid
            readonly property real least: 22 + 56 + 14 + 110 + 14 + 30 + 16
            readonly property real most: tools.x - 16
            readonly property real want: Math.max(controls.width, Math.min(722, row.width * 0.4))
            x: Math.max(least, Math.min((row.width - want) / 2, most - want)); width: Math.max(controls.width, Math.min(want, most - x)); height: 100
        }
        Row {
            id: about
            x: 22; y: 22; height: 56; spacing: 14
            Item {
                width: 56; height: 56
                CoverArt { anchors.fill: parent; app: player.app; pixels: 160; cover: player.app.currentCoverUrl || (player.song ? player.song.cover || "" : ""); seed: player.song ? player.song.title || "" : ""; icon: player.song && player.song.kind === "radio" ? "wifi" : "music" }
                Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.25) }
                Rectangle { visible: player.app.playing; anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: -4; width: 12; height: 12; rotation: 45; color: Theme.teal; border.width: 2; border.color: Theme.nav }
                MouseArea { anchors.fill: parent; enabled: !!player.song; cursorShape: Qt.PointingHandCursor; onClicked: player.app.nowPlaying = true }
            }
            Column {
                readonly property real room: mid.x - about.x - 56 - 14 - star.width - 14 - 16
                anchors.verticalCenter: parent.verticalCenter; width: Math.max(80, Math.min(Math.max(name.implicitWidth, who.implicitWidth), 300, room))
                Words { id: name; width: parent.width; text: !player.song ? qsTr("Nothing playing") : player.st.live && player.st.liveTitle ? player.st.liveTitle : player.song.title || ""; color: Theme.gold; font.pixelSize: 15; font.weight: Font.DemiBold }
                Words { id: who; width: parent.width; text: player.song ? player.song.artist || Menus.sourceLabel(player.song.source) : qsTr("Pick a playlist or search for a song"); color: Theme.creamA(0.7); font.pixelSize: 12 }
            }
            CtlButton { id: star; readonly property bool liked: !!player.song && player.app.isLiked(player.song.id); visible: !!player.song; anchors.verticalCenter: parent.verticalCenter; width: 30; icon: liked ? "star" : "starLine"; ink: liked ? Theme.gold : Theme.cream; tip: qsTr("Like · D"); onClicked: player.app.toggleLikeCurrent() }
        }
        Row {
            id: controls
            anchors.horizontalCenter: mid.horizontalCenter; y: 10; spacing: row.width < 1000 ? 10 : 18
            CtlButton { icon: "shuffle"; on: !!player.st.shuffle; tip: qsTr("Shuffle · S"); onClicked: player.app.toggleShuffle() }
            CtlButton { icon: "prev"; enabled: !!player.st.canPrev; tip: qsTr("Previous · P"); onClicked: player.app.prevTrack() }
            PlayDiamond { app: player.app }
            CtlButton { icon: "next"; enabled: !!player.st.canNext; tip: qsTr("Next · N"); onClicked: player.app.nextTrack() }
            CtlButton { icon: "repeat"; on: (player.st.repeat || "off") !== "off"; badge: player.st.repeat === "one" ? "1" : ""; tip: Menus.repeatLabel(player.st.repeat); onClicked: player.app.cycleRepeat() }
        }
        Item {
            x: mid.x; y: 61; width: mid.width; height: 22
            readonly property bool times: width >= 200
            Words { visible: parent.times; width: 40; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: player.st.live ? qsTr("LIVE") : Format.clock(seek.ms); color: Theme.creamA(0.65); font.pixelSize: 11; font.weight: Font.Medium; font.features: ({ tnum: 1 }) }
            Seek { id: seek; app: player.app; x: parent.times ? 48 : 0; width: parent.width - 2 * x }
            Words { visible: parent.times; anchors.right: parent.right; width: 40; anchors.verticalCenter: parent.verticalCenter; text: seek.total > 0 ? Format.clock(seek.total) : ""; color: Theme.creamA(0.65); font.pixelSize: 11; font.weight: Font.Medium; font.features: ({ tnum: 1 }) }
        }
        Row {
            id: tools
            anchors.right: parent.right; anchors.rightMargin: 24; y: 27; spacing: row.width < 1000 ? 6 : 16
            CornerTab { icon: "chat"; text: qsTr("Lyrics"); on: player.panel === "lyrics"; onClicked: player.panelPicked(on ? "" : "lyrics") }
            CornerTab { icon: "playlist"; text: qsTr("Queue"); on: player.panel === "queue"; onClicked: player.panelPicked(on ? "" : "queue") }
            VolumeKnob { app: player.app; overlay: player.overlay }
            CornerTab { text: qsTr("Expand", "music"); onClicked: player.app.nowPlaying = true }
        }
    }
}
