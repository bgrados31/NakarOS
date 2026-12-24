import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Quickshell.Io

// Lyrics: `nakar audio lyrics` reads them from the .lrc file beside it or from the track itself. If timed, they scroll automatically and
// clicking a line jumps to it.
Item {
    id: page
    required property var win
    property string path: ""
    property var lines: []
    property bool sync: false
    property bool ready: false
    readonly property bool some: lines.length > 0
    readonly property int at: { if (!sync) return -1; let i = -1; while (i + 1 < lines.length && lines[i + 1].t <= win.pos + 250) i++; return i; }
    onPathChanged: look()
    Component.onCompleted: look()
    function look() { read.running = false; lines = []; sync = false; ready = false; if (!path) return; read.forPath = path; read.command = win.nakar("audio", "lyrics", path); read.running = true; }
    Process {
        id: read
        property string forPath: ""
        stdout: StdioCollector { onStreamFinished: { if (read.forPath !== page.path) return; let r = {}; try { r = JSON.parse(text); } catch (e) {} page.sync = !!r.sync; page.lines = r.lines || []; page.ready = true; } }
    }
    property bool free: false             // the user scrolled the lyrics: do not snatch them away
    Timer { id: hold; interval: 4000; onTriggered: { page.free = false; page.follow(); } }
    function follow() { if (sync && !free && at >= 0) { glide.stop(); const was = view.contentY; view.positionViewAtIndex(at, ListView.Center); const to = view.contentY; if (Theme.plain) return; view.contentY = was; glide.to = to; glide.start(); } }
    onAtChanged: follow()
    NumberAnimation { id: glide; target: view; property: "contentY"; duration: 520; easing.type: Easing.OutCubic }
    ListView {
        id: view
        anchors.fill: parent
        clip: true; boundsBehavior: Flickable.StopAtBounds; spacing: page.sync ? 14 : 6
        topMargin: page.sync ? height * 0.3 : 10; bottomMargin: page.sync ? height * 0.5 : 60
        model: page.lines
        onMovementStarted: { glide.stop(); page.free = true; hold.restart(); }
        onMovementEnded: hold.restart()
        delegate: Text {
            id: line
            required property var modelData
            required property int index
            readonly property bool on: index === page.at
            width: ListView.view.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
            text: modelData.text || (page.sync ? "·  ·  ·" : " ")
            color: Theme.cream; opacity: !page.sync ? 0.92 : on ? 1 : over.containsMouse ? 0.7 : 0.4
            font.family: page.sync ? Theme.display : Theme.ui; font.pixelSize: page.sync ? 26 : 16; font.weight: page.sync ? 700 : 520; lineHeight: 1.1
            Behavior on opacity { NumberAnimation { duration: 260 } }
            MouseArea { id: over; enabled: page.sync; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { page.free = false; page.win.player.position = line.modelData.t; } }
        }
    }
    Blank { visible: page.ready && !page.some; icon: "lines"; title: qsTr("No lyrics"); text: qsTr("If you save a matching .lrc file next to the song, lyrics will sync automatically.") }
}
