// The trash: how much there is in it, opening it and emptying it. Files does the work; here it is only watched, without polling.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root
    required property string bin
    property string folder: ""                 // where what is thrown away stays
    readonly property int count: files.item?.count ?? 0
    signal thrown()                            // something has just arrived
    signal emptied()                           // it had something and now it does not

    function open() { if (folder) Quickshell.execDetached([bin, "app", "files", folder]) }
    // For good: whoever calls this has already asked the person
    function empty() { if (count) wipe.running = true }

    property int before: 0
    onCountChanged: { if (before && !count) emptied(); before = count }
    LazyLoader { id: files; active: root.folder !== ""; Watch { folder: "file://" + root.folder; showDirs: true; showHidden: true; onArrived: root.thrown() } }
    Process { running: true; command: ["sh", "-c", 'd="${XDG_DATA_HOME:-$HOME/.local/share}/Trash/files"; umask 077; mkdir -p "$d" && printf %s "$d"']; stdout: StdioCollector { onStreamFinished: root.folder = text } }
    Process { id: wipe; command: [root.bin, "files", "empty"] }
}
