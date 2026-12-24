import QtQuick
import Nakar.Parts
import QtMultimedia
import "../Media.js" as Media

// The video's bar along its bottom edge: play / pause, time, seek, length, mute and volume. It fades
// out while the video plays and the mouse rests (`wake()` brings it back); narrow videos drop the
// length, then the volume slider.
Item {
    id: ctl
    required property MediaPlayer player
    required property AudioOutput audio
    readonly property bool playing: player.playbackState === MediaPlayer.PlayingState
    property bool shown: true
    function wake() { shown = true; hideCtl.restart(); }
    height: 46
    opacity: shown || !playing ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: 200 } }
    Timer { id: hideCtl; interval: 2200; onTriggered: ctl.shown = false }

    Rectangle { anchors.fill: parent; color: Theme.navA(0.85); border.width: 1; border.color: Theme.creamA(0.12) }
    Item {
        id: playBtn
        x: 10; width: 32; height: parent.height
        VIcon { anchors.centerIn: parent; name: ctl.playing ? "pause" : "play"; size: 17; color: Theme.cream }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: ctl.playing ? ctl.player.pause() : ctl.player.play() }
    }
    Text {
        id: tNow
        anchors.left: playBtn.right; anchors.leftMargin: 8; anchors.verticalCenter: parent.verticalCenter
        text: Format.clock(ctl.player.position); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
    }
    SeekBar {
        anchors.left: tNow.right; anchors.leftMargin: 12; anchors.right: tEnd.left; anchors.rightMargin: 12
        anchors.verticalCenter: parent.verticalCenter; height: 22
        handle: true
        value: ctl.player.duration > 0 ? ctl.player.position / ctl.player.duration : 0
        onMoved: v => { if (ctl.player.duration > 0) ctl.player.position = v * ctl.player.duration; }
    }
    Text {
        id: tEnd
        visible: ctl.width >= 240
        anchors.right: volBox.left; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter
        text: Format.clock(ctl.player.duration); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
    }
    Row {
        id: volBox
        anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
        spacing: 8
        Item {
            width: 24; height: 24
            VIcon { anchors.centerIn: parent; name: ctl.audio.muted || ctl.audio.volume === 0 ? "mute" : "speaker"; size: 16; color: ctl.audio.muted ? Theme.red : Theme.cream }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: ctl.audio.muted = !ctl.audio.muted }
        }
        SeekBar {
            visible: ctl.width >= 360
            width: 90; height: 24
            value: ctl.audio.volume
            onMoved: v => { ctl.audio.volume = v; ctl.audio.muted = false; }
        }
    }
}
