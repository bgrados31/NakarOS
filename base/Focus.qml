// Focusing for a while with Nako beside you: silences notifications, starts reading, and notifies when done, with its break and anything that arrived meanwhile.
// Survives logging out: remaining time is counted from the end timestamp.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var brain
    property var state_: ({})                // {until, from, was: already muted?, rest: when break ends, last: minutes of last session, days: {"2026-12-23": minutes}}
    readonly property bool on: (state_.until ?? 0) > 0
    readonly property bool resting: (state_.rest ?? 0) > 0
    property double now: Date.now()
    readonly property double left: Math.max(0, (state_.until ?? 0) - now)
    readonly property real done: on ? Math.min(1, 1 - left / Math.max(1, state_.until - state_.from)) : 0
    readonly property int usual: brain.cfg.focus.minutes
    readonly property int breather: brain.cfg.focus.rest
    function key(t) { return Qt.formatDate(new Date(t), "yyyy-MM-dd") }
    readonly property int today: Math.round((state_.days ?? {})[key(now)] ?? 0)
    function keep(more) { state_ = Object.assign({}, state_, more); store.setText(JSON.stringify(state_) + "\n") }
    function span(ms) { const m = Math.max(1, Math.round(ms / 60000)), h = Math.floor(m / 60); return h ? m % 60 ? qsTr("%1 h %2 min").arg(h).arg(m % 60) : h === 1 ? qsTr("one hour") : qsTr("%1 hours").arg(h) : m === 1 ? qsTr("one minute") : qsTr("%1 minutes").arg(m) }

    function start(ms) {
        const t = Date.now(), long = Math.max(60000, Math.min(6 * 3600000, ms || usual * 60000))
        if (on) count(t)
        keep({until: t + long, from: t, rest: 0, was: on ? state_.was === true : nakar.notices.manualQuiet, last: Math.round(long / 60000)})
        now = t; nakar.notices.setQuiet(true)
        brain.body?.act("openBook")
        return qsTr("%1. Notifications can wait, and I'll read right here").arg(cap(span(long)))
    }
    function cap(s) { return s.charAt(0).toUpperCase() + s.slice(1) }
    // Records elapsed time
    function count(t) {
        const min = (Math.min(t, state_.until) - state_.from) / 60000, d = Object.assign({}, state_.days ?? {}), k = key(state_.from)
        d[k] = (d[k] ?? 0) + Math.max(0, min)
        const keys = Object.keys(d).sort()
        for (const old of keys.slice(0, Math.max(0, keys.length - 60))) delete d[old]
        state_ = Object.assign({}, state_, {days: d})
        return min
    }
    function release() { const was = state_.was === true; nakar.notices.setQuiet(was) }
    function stop() {
        if (resting && !on) { keep({rest: 0}); return qsTr("Break over") }
        if (!on) return qsTr("We weren't doing anything")
        const min = count(Date.now()), more = arrived()
        keep({until: 0}); release()
        return (min < 1 ? qsTr("Let's stop here") : qsTr("Let's stop here. That's %1").arg(span(min * 60000))) + (more ? ". " + more : "")
    }
    function say() { return on ? qsTr("%1 left").arg(span(left)) : resting ? qsTr("%1 of break left").arg(span(state_.rest - Date.now())) : qsTr("Nothing's running right now") }
    function sum() { const m = today + (on ? Math.round((Date.now() - state_.from) / 60000) : 0); return m < 1 ? qsTr("Nothing yet today. Shall we start?") : qsTr("%1 so far today").arg(span(m * 60000)) }
    function rest(ms) {
        if (on) { count(Date.now()); keep({until: 0}); release() }
        const long = Math.max(60000, Math.min(2 * 3600000, ms || breather * 60000))
        keep({rest: Date.now() + long}); now = Date.now()
        return qsTr("Break: %1. Water, stretch and look far away").arg(span(long))
    }
    // What arrived in the meantime, without reading it
    function arrived() { const n = nakar.notices.list.filter(it => it.time > state_.from && !it.own).length; return n ? n === 1 ? qsTr("One notification came in meanwhile") : qsTr("%1 notifications came in meanwhile").arg(n) : "" }
    function over() {
        now = Date.now()
        if (on && left <= 0) {
            const min = count(now), more = arrived(), late = now - state_.until > 10 * 60000
            keep({until: 0}); release()
            if (late) return        // ended while the computer was off: no longer relevant
            brain.announce(qsTr("%1!").arg(cap(span(min * 60000))) + (more ? " " + more + "." : "") + " " + qsTr("Take a break? %1").arg(span(breather * 60000)), [{id: "rest", text: qsTr("Take a break"), main: true}, {id: "other", text: qsTr("Another round")}, {id: "end", text: qsTr("That's enough")}], id => {
                if (id === "rest") root.brain.say(root.rest(0)); else if (id === "other") root.brain.say(root.start((root.state_.last ?? root.usual) * 60000)); else root.brain.say(root.sum())
            })
            Sound.play("done")
            if (min >= 20) brain.treasures.gift()
            brain.body?.act("celebrate")
        } else if (resting && !on && state_.rest <= now) {
            const late = now - state_.rest > 10 * 60000
            keep({rest: 0}); if (late) return
            brain.announce(qsTr("Break's over. Another round?"), [{id: "other", text: qsTr("Let's go"), main: true}, {id: "end", text: qsTr("That's it for today")}], id => { if (id === "other") root.brain.say(root.start((root.state_.last ?? root.usual) * 60000)); else root.brain.say(root.sum()) })
        }
    }
    // Notifies on time; and every few moments, updates the growing progress line
    Timer { running: root.on || root.resting; repeat: true; interval: Math.max(200, Math.min(15000, (root.on ? root.state_.until : root.state_.rest) - root.now)); onTriggered: root.over() }
    FileView {
        id: store
        path: root.nakar.orders.stateDir + "/focus.json"
        printErrors: false; blockLoading: true
        onLoaded: { try { root.state_ = JSON.parse(text() || "{}") } catch (e) {} root.now = Date.now() }
    }
}
