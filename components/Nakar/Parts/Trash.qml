import QtQuick
import Quickshell.Io

// Send files to the trash and restore them: those from this window, most recent batch first.
Item {
    id: bin
    required property var win
    property var binned: []              // batches of paths
    readonly property bool busy: job.running
    signal trashed(var paths)
    signal recovered(var paths)
    signal said(string text, bool bad)
    function trash(paths) { if (paths.length && !busy) job.start("put", paths); }
    function undo() {
        if (busy) return;
        if (!binned.length) said(qsTr("NOTHING TO UNDO"), false);
        else job.start("undo", binned[binned.length - 1]);
    }
    Process {
        id: job
        property string op
        property var paths: []
        property var left: []            // undo goes one at a time
        property int worst: 0
        function start(o, list) {
            op = o; paths = list; worst = 0;
            left = o === "put" ? [] : list.slice(1);
            command = bin.win.nakar("trash", o, ...(o === "put" ? list : [list[0]]));
            running = true;
        }
        onExited: code => {
            worst = Math.max(worst, code);
            if (left.length) { const p = left[0]; left = left.slice(1); command = bin.win.nakar("trash", op, p); Qt.callLater(() => job.running = true); return; }
            const many = paths.length > 1, ok = worst === 0;
            if (op === "put") {
                if (ok) { bin.binned = bin.binned.concat([paths]); bin.trashed(paths); }
                bin.said(ok ? (many ? qsTr("%1 moved to Trash · Ctrl+Z to undo").arg(paths.length) : qsTr("Moved to Trash · Ctrl+Z to undo")) : many ? qsTr("Couldn't delete all items") : qsTr("Couldn't move to Trash"), !ok);
                return;
            }
            bin.binned = bin.binned.slice(0, -1);
            if (ok) bin.recovered(paths);
            bin.said(ok ? (many ? qsTr("RESTORED", "plural") : qsTr("RESTORED")) : worst === 4 ? qsTr("Another file already has that name") : qsTr("Couldn't restore"), !ok);
        }
    }
}
