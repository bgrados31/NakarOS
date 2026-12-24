import QtQuick
import Nakar.Parts
import Quickshell.Io

// The picture for one sound file: its embedded art (cached as jpg by nakar audio artwork) or its folder's
// cover / folder / front image; `url` stays empty when there is none.
Item {
    id: root
    required property var win
    property string path: ""
    property string url: ""
    visible: false
    onPathChanged: look()
    Component.onCompleted: look()
    function look() {
        proc.running = false;
        url = "";
        if (!path) return;
        proc.forPath = path;
        proc.command = win.nakar("audio", "artwork", path, win.coverDir + "/" + Qt.md5(path) + ".jpg");
        proc.running = true;
    }
    Process {
        id: proc
        property string forPath: ""
        stdout: StdioCollector { onStreamFinished: { const p = text.replace(/\n$/, ""); if (proc.forPath === root.path && p) root.url = Format.url(p); } }
    }
}
