import QtQuick
import QtMultimedia
import Nakar.Parts
import Nakar.Nacre

// Video controls in an island over the video. Hides during playback; `wake()` brings it back.
Item {
    id: bar
    required property var stage
    required property var win
    readonly property var player: stage.player
    readonly property var audio: stage.audio
    property bool shown: true
    function wake() { shown = true; rest.restart(); }
    // subtitles and, if multiple, audio language
    function pick() {
        const menu = win.look.menu, subs = stage.subs, sounds = player.audioTracks;
        menu.act = a => a.startsWith("audio:") ? player.activeAudioTrack = Number(a.slice(6)) : subs.choose(a.slice(4));
        menu.openFrom(tracks, subs.options.map(o => ({ label: o.label, act: "sub:" + o.id, on: subs.chosen === o.id }))
            .concat(sounds.length > 1 ? [{ sep: true }] : [], sounds.length > 1 ? sounds.map((t, i) => ({ label: qsTr("Audio: %1").arg(subs.trackName(t, i)), act: "audio:" + i, on: player.activeAudioTrack === i })) : []), true);
    }
    height: 48
    opacity: shown || !stage.playing || hover.hovered ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: 200 } }
    HoverHandler { id: hover }
    Timer { id: rest; interval: 2400; running: true; onTriggered: bar.shown = false }
    Glass { anchors.fill: parent; color: "#101012"; tint: 0.72; shadow: false }
    Row {
        id: left
        x: 6; anchors.verticalCenter: parent.verticalCenter
        RoundButton { ink: "#ffffff"; icon: bar.stage.playing ? "pause" : "play"; tip: qsTr("Pause  ·  Space"); onClicked: bar.stage.togglePlay() }
    }
    Say { id: now; anchors.left: left.right; anchors.leftMargin: 6; anchors.verticalCenter: parent.verticalCenter; color: "#ffffff"; size: 12.5; strong: 620; text: Format.clock(bar.player.position) }
    Vessel {
        anchors.left: now.right; anchors.right: right.left; anchors.margins: 12; anchors.verticalCenter: parent.verticalCenter
        value: bar.player.duration > 0 ? bar.player.position / bar.player.duration : 0
        step: 0.02
        onMoved: v => { if (bar.player.duration > 0) bar.player.position = v * bar.player.duration; }
    }
    Row {
        id: right
        anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        Say { visible: bar.width >= 260; anchors.verticalCenter: parent.verticalCenter; color: Qt.rgba(1, 1, 1, 0.75); size: 12.5; rightPadding: 6; text: Format.clock(bar.player.duration) }
        RoundButton { ink: "#ffffff"; icon: bar.audio.muted || bar.audio.volume === 0 ? "mute" : "speaker"; tip: qsTr("Mute  ·  M"); onClicked: bar.stage.toggleMute() }
        Vessel { visible: bar.width >= 440; width: 80; anchors.verticalCenter: parent.verticalCenter; value: bar.audio.muted ? 0 : bar.audio.volume; onMoved: v => { bar.win.prefs.volume = v; bar.audio.muted = false; } }
        Item { visible: bar.width >= 440; width: 6; height: 1 }
        RoundButton { id: tracks; visible: bar.stage.subs.options.length > 1 || bar.player.audioTracks.length > 1; ink: "#ffffff"; icon: "subs"; on: bar.stage.subs.chosen !== ""; tip: qsTr("Subtitles and audio  ·  S"); onClicked: bar.pick() }
        RoundButton { visible: bar.width >= 320; ink: "#ffffff"; label: String(bar.player.playbackRate).replace(".", Qt.locale().decimalPoint) + "×"; size: 32; tip: qsTr("Speed"); onClicked: { const all = [1, 1.25, 1.5, 2, 0.5]; bar.player.playbackRate = all[(all.indexOf(bar.player.playbackRate) + 1) % all.length]; } }
        RoundButton { ink: "#ffffff"; icon: "full"; tip: qsTr("Fullscreen  ·  F"); onClicked: bar.win.toggleFull() }
    }
}
