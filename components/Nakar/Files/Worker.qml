import QtQuick
import Quickshell.Io

// An errand for `nakar` that talks while running: run(command, options, cb, onLine) writes the options, hands each progress line
// to onLine(line, reply), and the last one, with `ok` or `error`, to cb. `stop(errand)` cancels it.
Item {
    id: worker
    required property var command                // function: arguments → full command
    property int running: 0

    function run(args, opts, cb, onLine) {
        const p = proc.createObject(worker, { command: worker.command(args), opts: opts || {}, done: cb || null, onLine: onLine || null });
        worker.running++;
        p.running = true;
        return p;
    }
    function stop(p) { if (p && p.running) p.say({ cancel: true }); }

    Component {
        id: proc
        Process {
            id: p
            property var opts
            property var done
            property var onLine
            property var last: null
            function say(o) { write(JSON.stringify(o) + "\n"); }
            stdinEnabled: true
            onStarted: say(opts)
            stdout: SplitParser {
                onRead: line => {
                    let r; try { r = JSON.parse(line); } catch (e) { return; }
                    if (r.ok !== undefined || r.error !== undefined) p.last = r; else if (p.onLine) p.onLine(r, p.say);
                }
            }
            onExited: Qt.callLater(finish)
            function finish() {
                worker.running--;
                const d = p.done, r = p.last || { error: qsTr("Couldn't finish"), code: "broken" };
                p.done = null;
                if (d) d(r);
                p.destroy();
            }
        }
    }
}
