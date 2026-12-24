import QtQuick
import Nakar.Parts

// Undo (Ctrl+Z) and redo (Ctrl+Y). Each step records what it created (`made`), moved (`moved`: [now, before]), and trashed
// (`trashed`) with its trash location (`at`): multiple items with the same name may exist. Undo never deletes: created items
// go to the trash.
QtObject {
    id: undo
    required property var app
    property var past: []
    property var future: []
    readonly property string verb: past.length ? past[past.length - 1].verb : ""
    readonly property string nextVerb: future.length ? future[future.length - 1].verb : ""

    function note(verb, label, what) {
        const s = { verb: verb, label: label, made: what.made || [], moved: what.moved || [], trashed: what.trashed || [], at: what.at || [], madeAt: [] };
        if (!s.made.length && !s.moved.length && !s.trashed.length) return;
        past = past.concat([s]).slice(-40);
        future = [];
    }
    // "copy 2 items"
    function count(verb, what) {
        const n = (what.made || []).length + (what.moved || []).length || (what.trashed || []).length;
        note(verb, qsTr("%1 %2").arg(verb, Format.plural(n, qsTr("item"), qsTr("items"))), what);
    }

    function back() {
        if (!past.length) return app.say(qsTr("Nothing to undo"));
        const s = past[past.length - 1];
        past = past.slice(0, -1);
        steps(s.label, qsTr("Undone"), [["trash", s.made, at => s.madeAt = at], ["unmove", flat(s.moved)], ["untrash", s.at.length ? s.at : s.trashed]], ok => { if (ok) future = future.concat([s]); });
    }
    function forward() {
        if (!future.length) return app.say(qsTr("Nothing to redo"));
        const s = future[future.length - 1];
        future = future.slice(0, -1);
        steps(s.label, qsTr("Redone"), [["trash", s.trashed, at => s.at = at], ["unmove", flat(s.moved.map(p => [p[1], p[0]]))], ["untrash", s.madeAt.length ? s.madeAt : s.made]], ok => { if (ok) past = past.concat([s]); });
    }
    function flat(pairs) { return pairs.reduce((a, p) => a.concat(p), []); }

    // each command waits for the previous one; a failure does not stop the rest, but is reported
    function steps(label, word, list, done) {
        const all = list.filter(o => o[1].length), bad = [];
        let good = 0, show = "";
        const next = i => {
            if (i === all.length) {
                if (show) app.pendingSelect = show;
                app.say(bad.length ? (good ? qsTr("%1 partially: %2").arg(word, bad.join(" · ")) : qsTr("Couldn't do that: %1").arg(bad.join(" · "))) : qsTr("%1: %2").arg(word, label), bad.length > 0);
                return done(!bad.length);
            }
            const after = r => {
                if (all[i][2]) all[i][2](r.at || []);
                if (r.ok) good++; else bad.push(String(r.msg).split(" · ").slice(-1)[0]);
                if (r.path) { good++; show = r.path; }
                next(i + 1);
            };
            if (all[i][0] === "trash") app.trashPaths(all[i][1], after); else app.run([all[i][0]].concat(all[i][1]), after);
        };
        next(0);
    }
}
