import QtQuick
import Quickshell.Io

// Sends work to `nakar files` and delivers its reply: run(args, cb). Each progress line arrives at onLine.
// `transfers` are in-flight copies and moves with their progress; cancel(key) stops one.
Item {
    id: engine
    required property var command                // function: arguments → full command
    signal wrote()                               // something changed on disk
    signal said(string text, bool bad)
    signal busy(string text)                     // starts a long job without a bar; `idle` when done
    signal idle()

    readonly property var writes: ["copy", "move", "auto", "trash", "delete", "deltrash", "restore", "empty", "rename", "renamemany", "mkdir", "touch",
                                   "fromtemplate", "extract", "compress", "duplicate", "mount", "eject", "untrash", "unmove", "shrink"]
    readonly property var tracked: ["copy", "move", "auto", "shrink"]
    readonly property var busyText: ({ extract: qsTr("Extracting…"), compress: qsTr("Compressing…"), duplicate: qsTr("Duplicating…"), trash: qsTr("Moving to Trash…"), delete: qsTr("Deleting…"),
                                       deltrash: qsTr("Deleting…"), empty: qsTr("Emptying Trash…"), mount: qsTr("Mounting drive…"), eject: qsTr("Ejecting…") })
    property var jobs: []                        // the arguments for what is being written
    function touches(path) { return jobs.some(a => a.some(x => x === path || String(x).startsWith(path + "/"))); }

    property var transfers: []                   // { key, op, p, t, n, of, f, d, dp, dt, r, started, cancelling }
    property int nextKey: 0
    property var procs: ({})
    // what is being written now: destination → progress (0…1)
    readonly property var writing: {
        const m = {};
        transfers.forEach(t => { if (t.d) m[t.d] = t.dt > 0 ? Math.min(1, t.dp / t.dt) : 0; });
        return m;
    }
    function patch(key, fields) { transfers = transfers.map(t => t.key === key ? Object.assign({}, t, fields) : t); }
    function cancel(key) { if (procs[key]) { patch(key, { cancelling: true }); procs[key].signal(15); } }

    function run(args, cb, onLine, env) {
        const op = args[0], write = writes.indexOf(op) >= 0, track = tracked.indexOf(op) >= 0, talk = !!busyText[op];
        const p = proc.createObject(engine, { command: engine.command(args) });
        p.onLine = onLine || null;
        if (env) p.environment = env;
        if (talk) busy(busyText[op]);
        if (write) jobs = jobs.concat([args]);
        if (track) {
            p.key = ++nextKey;
            procs[p.key] = p;
            const n = args.filter(a => !String(a).startsWith("--policy=")).length - (op === "shrink" ? 1 : 2);
            transfers = transfers.concat([{ key: p.key, op: op, p: 0, t: 0, n: 0, of: n, f: "", d: "", dp: 0, dt: 0, r: false, started: Date.now(), cancelling: false }]);
        }
        p.done = r => {
            if (track) { transfers = transfers.filter(t => t.key !== p.key); delete procs[p.key]; }
            if (write) jobs = jobs.filter(a => a !== args);
            if (talk) idle();
            if (write) wrote();
            if (cb) cb(r); else if (write || !r.ok) said(r.msg, !r.ok);
        };
        p.running = true;
        return p;
    }
    Component {
        id: proc
        Process {
            id: p
            property var done: null
            property var onLine: null
            property int key: 0
            stderr: SplitParser {
                onRead: line => {
                    let g; try { g = JSON.parse(line); } catch (e) { return; }
                    if (p.key) engine.patch(p.key, g); else if (p.onLine) p.onLine(g);
                }
            }
            stdout: StdioCollector {
                onStreamFinished: {
                    let r; try { r = JSON.parse(text.trim().split("\n").pop()); } catch (e) { r = { ok: false, msg: qsTr("Couldn't finish") }; }
                    const d = p.done; p.done = null;
                    if (d) d(r);
                    Qt.callLater(() => p.destroy());
                }
            }
        }
    }
}
