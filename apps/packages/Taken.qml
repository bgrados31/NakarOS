import QtQuick
import Nakar.Parts
import Quickshell.Io

// Items pulled out without full extraction: to preview, open, copy, or drag out. Stored in a separate auto-cleaned
// folder. If an opened file changes, offer to save it back into the archive.
Item {
    id: taken
    required property var app
    property var copies: ({})                    // internal path -> temp copy outside
    property var opened: []                      // [{ entry, path }]
    property int count: 0
    function forget() { copies = {}; opened = []; }

    function one(e, cb) {
        if (copies[e.path]) return cb(copies[e.path]);
        app.work.talk(["show", app.pack.file, app.pack.inner(e.path)], () => ({ password: app.pack.password }), r => {
            if (!r.ok) { if (r.code !== "cancelled") app.work.fail(r); return cb(""); }
            copies[e.path] = r.path;
            cb(r.path);
        });
    }
    // several at once with their folders; cb([paths]) only on success
    function many(list, cb) {
        const base = list.every(e => app.dir === "/" || e.path.startsWith(app.dir + "/")) ? app.dir : "/";
        const to = app.takenDir + "/v-" + app.stamp + "-" + (++count);
        app.work.start("take", ["extract", app.pack.file, to], () => ({ password: app.pack.password, only: list.map(e => app.pack.inner(e.path)), base: app.pack.inner(base), smart: false, rule: "replace" }),
                       () => cb(list.map(e => to + e.path.slice(base === "/" ? 0 : base.length))));
    }
    function open(e) {
        app.say(qsTr("Opening \"%1\"…").arg(e.name));
        one(e, p => {
            if (!p) return;
            app.engine.run(["open", p], r => { if (!r.ok) app.say(r.noexec ? qsTr("This is a program: extract it first to run it") : r.msg, true); });
            if (app.pack.canEdit && !opened.some(o => o.path === p)) opened = opened.concat([{ entry: e, path: p }]);
        });
    }
    Repeater {
        model: taken.opened
        Item {
            id: one
            required property var modelData
            FileView { path: one.modelData.path; preload: false; watchChanges: true; printErrors: false; onFileChanged: settle.restart() }
            Timer { id: settle; interval: 900; onTriggered: taken.app.actions.saveBack(one.modelData.entry, one.modelData.path) }
        }
    }
}
