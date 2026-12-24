import QtQuick
import Quickshell.Io

// The Player exposed to the rest of the desktop (MPRIS): keyboard media keys, control center, headphones,
// and phone see and control it. `nakar audio mpris` does the work: it gets state updates and returns commands.
Item {
    id: remote
    required property var win
    readonly property var player: win.player
    // reported state; position is separate because it changes continuously
    readonly property var facts: ({
        state: win.playing ? "playing" : win.cur ? "paused" : "stopped",
        title: win.shownTitle, artist: win.tagArtist || (win.cur && win.cur.artist) || "", album: win.tagAlbum, cover: win.cover, path: win.curPath,
        dur: Math.round(player.duration), rate: win.speed, volume: win.volume, shuffle: win.shuffle,
        loop: ["none", "list", "track"][win.repeat], next: win.items.length > 1, prev: win.items.length > 1
    })
    onFactsChanged: soon.restart()
    // a seek: the clock over there is no longer valid
    property real last: 0
    Connections { target: remote.win; function onPosChanged() { if (Math.abs(remote.win.pos - remote.last) > 1200) soon.restart(); remote.last = remote.win.pos; } }
    Timer { id: soon; interval: 80; onTriggered: { if (!remote.win.cur && !link.running) return; if (!link.running && !link.tried) { link.tried = true; link.running = true; } remote.tell(); } }
    function tell() { if (link.running) link.write(JSON.stringify(Object.assign({pos: Math.round(player.position)}, facts)) + "\n"); }
    Process {
        id: link
        property bool tried: false          // if unavailable, the Player still works normally
        command: remote.win.nakar("audio", "mpris", qsTr("Player"), "org.nakar.player")
        stdinEnabled: true
        onStarted: remote.tell()
        stdout: SplitParser { onRead: line => { let o = null; try { o = JSON.parse(line); } catch (e) { return; } remote.obey(o); } }
    }
    function obey(o) {
        const w = win;
        if (o.do === "toggle") w.toggle();
        else if (o.do === "play") { if (!w.playing) w.toggle(); }
        else if (o.do === "pause" || o.do === "stop") { if (w.playing) w.toggle(); }
        else if (o.do === "next") w.go(1);
        else if (o.do === "prev") w.go(-1);
        else if (o.do === "seek") player.position = o.pos;
        else if (o.do === "by") w.seekBy(o.ms);
        else if (o.do === "volume") w.setVolume(o.v);
        else if (o.do === "rate") w.setSpeed(w.speeds.reduce((a, b) => Math.abs(b - o.v) < Math.abs(a - o.v) ? b : a));
        else if (o.do === "shuffle") w.setShuffle(o.v);
        else if (o.do === "loop") w.repeat = Math.max(0, ["none", "list", "track"].indexOf(o.v));
        else if (o.do === "open") w.openFile(o.path);
        else if (o.do === "raise") w.comeUp();
        else if (o.do === "quit") Qt.quit();
        soon.restart();
    }
}
