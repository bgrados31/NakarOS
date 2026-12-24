import QtQuick
import Quickshell.Io

// Pick in Collection without leaving the app: folder(from, cb) a folder, files(from, cb, options) one or more files.
// save(from, name, cb, options) asks where to save and returns a path. cb([paths]) only fires if something was picked.
Item {
    id: chooser
    required property string bin
    readonly property bool open: proc.running
    function folder(from, cb, title) { ask("folder", from, cb, { title: title || "", accept: "" }); }
    // opciones: { title, accept, many, filters: [{ name, globs }] }
    function files(from, cb, o) { ask("open", from, cb, o || {}); }
    // save: with what name and where; if it already exists, the dialog itself asks. Options: { title, accept, filters }
    function save(from, name, cb, o) { ask("save", from, p => cb(p[0]), Object.assign({ name: name }, o || {})); }
    function ask(mode, from, cb, o) {
        if (proc.running) return;
        proc.cb = cb;
        proc.command = ["sh", "-c", 'export NAKAR_CHOOSE_OUTPUT=$(mktemp); "$1" app files "$2" >/dev/null 2>&1; cat "$NAKAR_CHOOSE_OUTPUT"; rm -f -- "$NAKAR_CHOOSE_OUTPUT"', "sh", bin, from];
        proc.environment = { NAKAR_CHOOSE: mode, NAKAR_CHOOSE_TITLE: o.title || "", NAKAR_CHOOSE_NAME: o.name || "", NAKAR_CHOOSE_ACCEPT: o.accept || "", NAKAR_CHOOSE_SEVERAL: o.many ? "1" : "0", NAKAR_CHOOSE_FILTERS: JSON.stringify(o.filters || []) };
        proc.running = true;
    }
    Process {
        id: proc
        property var cb: null
        stdout: StdioCollector {
            onStreamFinished: {
                let r; try { r = JSON.parse(text); } catch (e) { return; }
                if (r.paths && r.paths.length) proc.cb(r.paths);
            }
        }
    }
}
