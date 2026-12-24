import QtQuick
import Nakar.Parts

// Archive jobs: one at a time, with progress (`job`) and result (`last`). Answers engine prompts
// along the way: password, overwrite handling, and whether to continue when something small expands hugely.
Item {
    id: work
    required property var app
    required property var ask
    required property var clash
    property var job: null                       // { kind, done, total, file, speed, left, cancelling }
    property var last: null                      // { kind, text, path, open: there is an archive to open }
    readonly property bool busy: job !== null
    property bool shown: false                   // slow enough to show it
    readonly property real level: job && job.total > 0 ? Math.min(1, job.done / job.total) : 0
    readonly property var words: ({ extract: qsTr("Extracting"), test: qsTr("Testing"), add: qsTr("Adding"), remove: qsTr("Removing"), rename: qsTr("Renaming"), move: qsTr("Moving"), mkdir: qsTr("Creating folder"),
                                    make: qsTr("Compressing"), convert: qsTr("Converting"), password: qsTr("Changing password"), take: qsTr("Unpacking"), save: qsTr("Saving"), undo: qsTr("Undoing") })
    readonly property string word: job ? job.cancelling ? qsTr("Canceling") : words[job.kind] || qsTr("Working") : ""
    readonly property string detail: !job ? "" : [job.file ? Format.baseName(job.file) : qsTr("Preparing…"), job.speed > 0 && job.total > 0 ? qsTr("%1/s").arg(Format.human(job.speed)) : "", job.left > 0 ? Format.left(job.left * 1000) : ""].filter(x => x).join("  ·  ")
    Timer { id: soon; interval: 280; onTriggered: work.shown = work.busy }

    property var proc: null
    function patch(o) { job = Object.assign({}, job, o); }
    // start a job; done(r) on success. `opts` can be a function: called again if the password changes
    // failed(r) can handle a failure if it returns true
    function start(kind, args, opts, done, failed) {
        if (busy) return app.say(qsTr("Wait for the current operation to finish"), true);
        last = null;
        job = { kind: kind, done: 0, total: 0, file: "", speed: 0, left: 0, cancelling: false };
        soon.restart();
        talk(args, opts, r => {
            job = null; shown = false; proc = null; soon.stop();
            if (r.ok) return done(r);
            if (failed && failed(r)) return;
            if (r.code !== "cancelled") fail(r); else app.say(qsTr("Canceled: nothing was left incomplete"));
        }, l => patch(l), p => { proc = p; if (job && job.cancelling) app.worker.stop(p); });
    }
    function cancel() { if (busy && !job.cancelling) { patch({ cancelling: true }); app.worker.stop(proc); } }
    function fail(r) {
        app.say(({ space: qsTr("Not enough space left on disk"), perm: qsTr("You don't have permission to write there"), damaged: qsTr("Archive is damaged or incomplete") })[r.code] || r.error, true);
    }

    // a full conversation with the engine, not recorded as a job
    function talk(args, opts, cb, onProgress, onStart) {
        const o = typeof opts === "function" ? opts() : opts;
        let given = o.password || "";
        const p = app.worker.run(args, o, r => {
            if (r.code !== "password") return cb(r);
            askPassword(given !== "", v => {
                app.pack.password = v;
                talk(args, () => Object.assign({}, typeof opts === "function" ? opts() : opts, { password: v }), cb, onProgress, onStart);
            }, () => cb({ error: qsTr("Canceled"), code: "cancelled" }));
        }, (l, say) => {
            if (l.ask === "exists") clash.ask(l.path, a => a ? say(a) : say({ cancel: true }));
            else if (l.ask === "bomb") {
                let yes = false;
                ask.confirm(qsTr("VERY LARGE SIZE"), qsTr("It is %1 now, but extracting will take %2. Only %3 free. If you don't trust the source, don't continue.").arg(Format.human(l.packed), Format.human(l.size), Format.human(l.free)),
                            () => { yes = true; say({ continue: true }); }, qsTr("CONTINUE"));
                onClose(() => { if (!yes) say({ cancel: true }); });
            }
            else if (onProgress && l.done !== undefined) onProgress(l);
        });
        if (onStart) onStart(p);
    }
    function askPassword(wrong, cb, no) {
        let got = false;
        ask.ask(wrong ? qsTr("WRONG PASSWORD") : qsTr("THIS ARCHIVE IS PASSWORD PROTECTED"), "", v => { got = true; cb(v); }, qsTr("CONTINUE"), true);
        onClose(() => { if (!got && no) no(); });
    }
    // prompt closes before returning the answer: check afterward
    property var closing: null
    function onClose(f) { closing = f; }
    Connections { target: work.ask; function onClosed() { const f = work.closing; work.closing = null; if (f) Qt.callLater(f); } }

    // ── undo: each change saves the previous archive state ──────────────────
    property var past: []                        // { label, keep }
    property var future: []
    property int keeps: 0
    function change(kind, opts, label, done) {
        const keep = app.takenDir + "/k-" + app.stamp + "-" + (++keeps), file = app.pack.file;
        start(kind, ["change", file], () => Object.assign({ password: app.pack.password, keep: keep }, opts), r => {
            const was = app.pack.password;
            if (opts.newPassword !== undefined) app.pack.password = opts.newPassword;
            if (r.kept) { past = past.concat([{ label: label, keep: keep, file: file, password: was }]).slice(-20); future = []; }
            app.changed();
            app.say(r.kept ? qsTr("%1  ·  Ctrl+Z to undo").arg(label) : label);
            if (done) done(r);
        });
    }
    function forget() { past = []; future = []; }
    function swap(redo) {
        const list = redo ? future : past, s = list[list.length - 1];
        if (!s) return app.say(redo ? qsTr("Nothing to redo") : qsTr("Nothing to undo"));
        start("undo", ["back", s.file, s.keep], {}, () => {
            const now = app.pack.password;
            app.pack.password = s.password; s.password = now;
            if (redo) { future = future.slice(0, -1); past = past.concat([s]); } else { past = past.slice(0, -1); future = future.concat([s]); }
            app.changed();
            const low = s.label[0].toLowerCase() + s.label.slice(1);
            app.say(redo ? qsTr("Redone: %1").arg(low) : qsTr("Undone: %1").arg(low));
        });
    }
}
