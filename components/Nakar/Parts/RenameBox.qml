import QtQuick
import Quickshell.Io

// Rename a file. The extension stays intact and it never overwrites another file.
Dialog {
    id: box
    property string path: ""
    readonly property string ending: Format.ext(path) ? path.substring(path.lastIndexOf(".")) : ""
    signal renamed(string from, string to)
    function open(p) {
        path = p; error = "";
        const name = Format.baseName(p);
        field.text = name.slice(0, name.length - ending.length);
        shown = true;
        field.focusAll();
    }
    title: qsTr("RENAME")
    accept: qsTr("CHANGE")
    busy: relocate.running
    canAccept: field.text.trim() !== "" && !field.text.includes("/")
    onAccepted: {
        const to = Format.dirName(path) + "/" + field.text.trim() + ending;
        if (to === path) { shown = false; return; }
        relocate.to = to;
        // mv -n is silent when it moves nothing, so check before and after
        relocate.command = ["sh", "-c", '[ ! -e "$2" ] && [ ! -L "$2" ] || exit 4; mv -nT -- "$1" "$2" && [ ! -e "$1" ]', "sh", path, to];
        relocate.running = true;
    }
    TextField { id: field; width: parent.width; suffix: box.ending; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
    Process {
        id: relocate
        property string to
        onExited: code => {
            if (code !== 0) { box.error = code === 4 ? qsTr("Another file already has that name.") : qsTr("Couldn't rename."); return; }
            const from = box.path;
            box.shown = false;
            box.renamed(from, to);
        }
    }
}
