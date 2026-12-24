import QtQuick
import Nakar.Parts
import Quickshell.Io

// Metadata for the open photo: camera info (`nakar photo data`), location, and file info.
// Only reads while `active`. A video returns file info only.
Item {
    id: info
    required property var win
    property bool active: false
    readonly property var cur: win.cur
    property var rows: []
    property var gps: null
    property bool reading: false
    function read() {
        rows = []; gps = null;
        if (!active || !cur || cur.video) return;
        reading = true;
        exif.running = false;
        exif.command = win.nakar("photo", "data", cur.path);
        exif.forPath = cur.path;
        exif.running = true;
    }
    // deferred slightly: `cur` can change during a binding evaluation that reads it, and clearing rows there caused a loop
    onActiveChanged: Qt.callLater(read)
    onCurChanged: Qt.callLater(read)
    Connections { target: info.win; function onEditsChanged() { Qt.callLater(info.read); } }   // rotated or overwritten
    Process {
        id: exif
        property string forPath: ""
        stdout: StdioCollector {
            onStreamFinished: {
                if (!info.cur || info.cur.path !== exif.forPath) return;
                let d = { rows: [], gps: null };
                try { d = JSON.parse(text); } catch (e) {}
                info.rows = d.rows || [];
                info.gps = d.gps || null;
                info.reading = false;
            }
        }
        onExited: info.reading = false
    }
    readonly property var fileRows: !cur ? [] : [
        [qsTr("SIZE"), [win.stageRes, Format.human(cur.size)].filter(t => t).join("  ·  ")],
        [qsTr("MODIFIED", "photo"), cur.time ? Qt.formatDateTime(new Date(cur.mtime || cur.time), qsTr("MM/dd/yyyy · HH:mm")) : ""]
    ].filter(r => r[1])
    readonly property string mapUrl: gps ? "https://www.openstreetmap.org/?mlat=" + gps[0] + "&mlon=" + gps[1] + "#map=16/" + gps[0] + "/" + gps[1] : ""
}
