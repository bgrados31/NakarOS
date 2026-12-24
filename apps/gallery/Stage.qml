import QtQuick
import Nakar.Parts
import QtMultimedia
import "Media.js" as Media

// The file floating in the middle of the viewer: a photo with zoom (the wheel zooms towards the cursor,
// the keys towards the centre) and pan, a GIF / WebP with frames playing, or the video with its controls;
// a shadow under it and a thin light edge, as on the screenshot viewer. A file that cannot be read says so.
Item {
    id: stage
    required property var win
    readonly property var cur: win.cur
    readonly property alias player: player
    readonly property alias audio: audio
    property bool framed: !win.full       // with shadow and border
    readonly property bool showsImage: !!cur && !cur.video
    readonly property bool showsVideo: !!cur && cur.video
    // a picture bigger than the image reader takes (≈ 8000 × 8000) is read again at most 8192 px a side
    property bool shrunk: false
    onCurChanged: { shrunk = false; fit(); }

    property real scaleK: -1          // -1: fitted to the stage
    readonly property real natW: showsImage ? photo.implicitWidth : video.sourceRect.width
    readonly property real natH: showsImage ? photo.implicitHeight : video.sourceRect.height
    readonly property real fitK: natW > 0 ? Math.min(1, Math.min(width / natW, height / natH)) : 1
    readonly property real k: scaleK < 0 ? fitK : scaleK
    readonly property bool fitted: scaleK < 0 || Math.abs(k - fitK) < 0.01
    readonly property string resText: natW > 0 && !shrunk ? Math.round(natW) + " × " + Math.round(natH) : ""
    readonly property bool failed: showsImage ? photo.status === Image.Error : showsVideo && player.error !== MediaPlayer.NoError
    readonly property bool ready: showsImage ? photo.status === Image.Ready : showsVideo && video.sourceRect.width > 0 && !failed
    readonly property bool animating: anim.on

    function fit() { scaleK = -1; flick.contentX = 0; flick.contentY = 0; }
    function current() { scaleK = 1; }
    // zoom range: half the fitted size up to 800 %
    readonly property real minK: fitK * 0.5
    readonly property real maxK: 8
    // zoom keeping the point (px, py) of the view still: the cursor for the wheel, the centre for the keys
    function zoomTo(nk, px, py) {
        if (!showsImage || photo.width <= 0) return;
        if (px === undefined) { px = flick.width / 2; py = flick.height / 2; }
        const rx = (flick.contentX + px - photo.x) / photo.width;
        const ry = (flick.contentY + py - photo.y) / photo.height;
        scaleK = Math.max(minK, Math.min(maxK, nk));
        flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, photo.x + rx * photo.width - px));
        flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, photo.y + ry * photo.height - py));
    }
    function zoomBy(f, px, py) { zoomTo(k * f, px, py); }

    readonly property bool playing: player.playbackState === MediaPlayer.PlayingState
    readonly property real duration: showsVideo ? player.duration : 0     // ms, 0 until it is known
    function togglePlay() { if (showsVideo) playing ? player.pause() : player.play(); }
    function toggleMute() { audio.muted = !audio.muted; }
    function stop() { player.stop(); }
    // ── a movie is not a clip: resume where it left off and do not auto-loop ──
    readonly property bool film: duration > 5 * 60000
    readonly property alias subs: subs
    function seek(d) { if (showsVideo && player.duration > 0) { player.position = Math.max(0, Math.min(player.duration - 200, player.position + d)); wakeControls(); } }
    function louder(d) { audio.muted = false; stage.win.prefs.volume = Math.max(0, Math.min(1, audio.volume + d)); wakeControls(); }
    property string seenPath: ""
    function remember() {
        if (!film || !seenPath) return;
        const at = player.position, all = win.prefs.seen, rest = {};
        const done = at < 30000 || at > duration - Math.min(120000, duration * 0.05);
        const keys = Object.keys(all).filter(k => k !== seenPath).slice(-60);      // the recent ones, not every single one ever
        for (const k of keys) rest[k] = all[k];
        if (!done) rest[seenPath] = Math.round(at);
        win.prefs.seen = rest;
    }
    Timer { interval: 10000; repeat: true; running: stage.film && stage.playing; onTriggered: stage.remember() }
    onPlayingChanged: if (!playing) remember()
    Component.onDestruction: remember()
    Subs { id: subs; path: player.url && stage.showsVideo ? stage.cur.path : ""; player: player }

    // what is on screen of the picture or the video, for its shadow and edge
    readonly property rect shown: showsImage
        ? Qt.rect(Math.max(0, photo.x - flick.contentX), Math.max(0, photo.y - flick.contentY),
                  Math.min(flick.width, photo.width), Math.min(flick.height, photo.height))
        : video.contentRect

    FloatShadow { visible: stage.framed && stage.ready; x: stage.shown.x; y: stage.shown.y; width: stage.shown.width; height: stage.shown.height }

    Flickable {
        id: flick
        anchors.fill: parent
        visible: stage.showsImage
        clip: true
        contentWidth: Math.max(width, photo.implicitWidth * stage.k)
        contentHeight: Math.max(height, photo.implicitHeight * stage.k)
        boundsBehavior: Flickable.StopAtBounds
        interactive: contentWidth > width || contentHeight > height
        Image {
            id: photo
            source: stage.showsImage ? stage.win.src(stage.cur.path) : ""
            sourceSize: stage.shrunk ? Qt.size(8192, 8192) : undefined
            asynchronous: true; smooth: true; mipmap: true; cache: false
            autoTransform: true
            width: implicitWidth * stage.k; height: implicitHeight * stage.k
            x: (flick.contentWidth - width) / 2; y: (flick.contentHeight - height) / 2
            opacity: status === Image.Ready && !anim.on ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 200 } }
            onStatusChanged: {
                if (status === Image.Ready) stage.fit();
                else if (status === Image.Error && !stage.shrunk) stage.shrunk = true;
            }
        }
        // the same file with its frames running, over the still once it has told it has more than one
        AnimatedImage {
            id: anim
            anchors.fill: photo
            source: photo.status === Image.Ready && photo.frameCount > 1 ? photo.source : ""
            smooth: true; cache: false
            readonly property bool on: status === AnimatedImage.Ready && playing
            visible: on
        }
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton
            onDoubleClicked: stage.fitted ? stage.current() : stage.fit()
            onWheel: w => stage.zoomBy(w.angleDelta.y > 0 ? 1.15 : 1 / 1.15, w.x - flick.contentX, w.y - flick.contentY)
        }
    }

    MediaPlayer {
        id: player
        // as text: reassigning the same URL would stop the video whenever the folder reloads
        readonly property string url: stage.showsVideo && !stage.win.home ? Format.url(stage.cur.path) : ""
        source: url
        videoOutput: video
        audioOutput: AudioOutput { id: audio; volume: stage.win.prefs.volume; }
        loops: duration > 60000 ? 1 : MediaPlayer.Infinite       // clips loop
        onMediaStatusChanged: if (mediaStatus === MediaPlayer.LoadedMedia || mediaStatus === MediaPlayer.BufferedMedia) {
            if (stage.seenPath === stage.cur.path) return;
            stage.seenPath = stage.cur.path;
            const at = stage.win.prefs.seen[stage.seenPath] || 0;
            if (at > 0 && at < duration) position = at;
        }
        // start as soon as the new file is set (asking before the source changes does nothing)
        onSourceChanged: if (source.toString() !== "") play()
    }
    VideoOutput {
        id: video
        anchors.fill: parent
        visible: stage.showsVideo && !stage.failed
        fillMode: VideoOutput.PreserveAspectFit
        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onClicked: stage.togglePlay()
            onDoubleClicked: { stage.togglePlay(); stage.win.toggleFull(); }
            onPositionChanged: controls.wake()
        }
    }
    // subtitles from a file; embedded subtitles are rendered by the player itself
    Text {
        visible: stage.showsVideo && !stage.failed && text !== ""
        text: subs.line
        readonly property real up: controls.item && controls.item.opacity > 0.5 ? controls.height + 2 * stage.controlsInset : stage.controlsInset + 6
        x: stage.shown.x + 20; width: stage.shown.width - 40; y: stage.shown.y + stage.shown.height - height - up
        horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; textFormat: Text.PlainText
        color: "#ffffff"; style: Text.Outline; styleColor: "#e0000000"
        font { family: Theme.ui; weight: 600; pixelSize: Math.max(15, Math.min(44, stage.shown.height * 0.05)) }
        Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 160 } }
    }
    function wakeControls() { controls.wake(); }
    // thin light edge, as on the screenshot viewer
    Rectangle {
        visible: stage.framed && stage.ready
        x: stage.shown.x; y: stage.shown.y; width: stage.shown.width; height: stage.shown.height
        color: "transparent"; border.width: 1; border.color: Theme.lineA(0.16)
    }
    // the video bar belongs to the face: receives `stage.player` and `stage.audio`, and has `wake()`
    property Component controls
    property real controlsInset: 14
    Loader {
        id: controls
        sourceComponent: stage.controls
        function wake() { if (item) item.wake(); }
        visible: stage.showsVideo && !stage.failed
        x: stage.shown.x + stage.controlsInset; width: Math.max(150, stage.shown.width - 2 * stage.controlsInset)
        y: stage.shown.y + stage.shown.height - height - stage.controlsInset
    }

    Note {
        visible: !stage.cur || stage.failed
        text: !stage.cur ? Theme.phrase(qsTr("No photos or videos in this folder"))
            : stage.showsVideo ? Theme.phrase(qsTr("Can't play this video")) : Theme.phrase(qsTr("CAN'T OPEN THIS IMAGE"))
    }
}
