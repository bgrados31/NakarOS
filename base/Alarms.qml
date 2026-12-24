// Alarms and timers for Clock. The app only writes them to `clock.json`; they ring here, so it does not need to stay open.
// Each one notifies with its island, even when Do not disturb is on, and rings until stopped or three minutes pass.
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Hours

Scope {
    id: root
    required property var notices
    required property var clock
    property string bin: "nakar"
    property var data: ({})
    readonly property var alarms: data.alarmList || []
    readonly property var timers: data.timerList || []
    readonly property var reminders: data.reminders || []       // {id, text, when (ms; 0 if repeating), time, days}
    signal rang(string id, string kind, string title, string body)  // for anyone who wants to word it their own way
    signal hushed(string id)

    // ── create from the desktop (Nako, Console): writes to the same file as Clock ──
    function newId() { return Date.now().toString(36) + Math.floor(Math.random() * 1296).toString(36) }
    function save(changes) { data = Object.assign({}, data, changes); file.setText(JSON.stringify(data, null, 1) + "\n"); settle(); check() }
    function addAlarm(hour, days, name) { save({alarmList: alarms.concat([{id: newId(), hour: hour, days: days || [], name: name || "", on: true, from: Date.now()}])}) }
    function addTimer(ms, name) { save({timerList: [{id: newId(), name: name || "", total: ms, end: Date.now() + ms, remains: 0}].concat(timers).slice(0, 12)}) }
    function remind(words, at, hour, days) { const each = days && days.length > 0; save({reminders: reminders.concat([{id: newId(), words: words, when: each ? 0 : at, hour: each ? hour : "", days: each ? days : []}])}) }
    function forget(id) { save({reminders: reminders.filter(r => r.id !== id)}) }
    function clear(what) { save(what === "alarmList" ? {alarmList: []} : what === "timerList" ? {timerList: []} : {reminders: []}) }
    function nextOf(r, from) { return r.days?.length ? Hours.next({on: true, hour: r.hour, days: r.days}, from) : r.when > from ? r.when : 0 }
    property var later: []               // "5 more minutes": {at, id, title, body}
    property var ringing: []             // currently ringing: [{id, sound}]
    property double seen: Date.now()     // checked up to this time
    property var upcoming: null          // next alarm: {at, alarm}
    readonly property var playing: player.command
    readonly property int lateMin: 10

    function check() {
        const now = Date.now(), from = seen
        seen = now
        for (const a of alarms) { const t = Hours.due(a, from, now); if (t) ring("alarm-" + a.id, a.name || qsTr("Alarm"), Qt.formatTime(new Date(t), "h:mm"), t, "alarm") }
        for (const c of timers) if (c.end > from && c.end <= now) ring("timer-" + c.id, c.name || qsTr("Time's up"), qsTr("%1 timer").arg(Hours.span(c.total)), c.end, "timer")
        // A reminder is not lost while the computer is off: it fires on wake
        const gone = reminders.filter(r => !r.days?.length && r.when <= now)
        for (const r of gone.concat(reminders.filter(r => r.days?.length && nextOf(r, from) && nextOf(r, from) <= now))) tell(r, r.when || nextOf(r, from))
        if (gone.length) { data = Object.assign({}, data, {reminders: reminders.filter(r => !gone.includes(r))}); file.setText(JSON.stringify(data, null, 1) + "\n") }
        const ripe = later.filter(l => l.at <= now)
        later = later.filter(l => l.at > now)
        for (const l of ripe) if (l.words) tell(l, l.at); else ring(l.id, l.title, l.body, l.at, "alarm")
        plan()
    }
    // Wakes right in time for the next one. The desktop clock also checks every minute so nothing is missed after suspend
    function plan() {
        const now = Date.now()
        upcoming = Hours.first(alarms, now)
        const soon = [upcoming ? upcoming.at : 0].concat(timers.map(c => c.end), later.map(l => l.at), reminders.map(r => nextOf(r, now))).filter(t => t > now)
        wake.stop()
        if (soon.length) { wake.interval = Math.max(20, Math.min(3600000, Math.min(...soon) - now + 5)); wake.start() }
    }
    function tell(r, at) {
        const id = "reminder-" + r.id, late = Date.now() - at > 120000
        const title = r.words || qsTr("It's time"), body = late ? qsTr("It was at %1").arg(Qt.formatTime(new Date(at), "h:mm")) : qsTr("You asked me to remind you")
        Sound.play("notice")
        notices.raise({id: id, app: qsTr("Reminder"), title: title, body: body, urgent: true, actions: [{id: "done", text: qsTr("Done")}, {id: "later", text: qsTr("In 10 minutes")}]}, key => {
            hushed(id)
            if (key === "later") { later = later.concat([{at: Date.now() + 600000, id: r.id, words: title}]); plan() }
        })
        rang(id, "reminder", title, body)
    }
    function ring(id, title, body, at, sound) {
        const alarm = sound === "alarm"
        if (Date.now() - at > lateMin * 60000)
            return notices.raise({id: id, title: alarm ? qsTr("The %1 alarm didn't ring").arg(Qt.formatTime(new Date(at), "h:mm")) : title, body: qsTr("The computer was asleep"), urgent: false, actions: []}, key => { if (key === "default") open() })
        const actions = [{id: "stop", text: qsTr("Stop")}]
        if (alarm) actions.push({id: "later", text: qsTr("5 more minutes")})
        ringing = ringing.filter(r => r.id !== id).concat([{id: id, sound: sound, until: Date.now() + 180000}])
        rang(id, sound, title, body)
        notices.raise({id: id, title: title, body: body, urgent: true, actions: actions}, key => {
            hush(id)
            if (key === "later") { later = later.concat([{at: Date.now() + 300000, id: id, title: title, body: body}]); plan() }
            else if (key === "default") open()
        })
    }
    // Anything removed, turned off, or restarted from Clock while ringing is silenced
    function settle() {
        const now = Date.now(), on = alarms.filter(a => a.on).map(a => "alarm-" + a.id).concat(timers.filter(c => c.end && c.end <= now).map(c => "timer-" + c.id))
        ringing.filter(r => !on.includes(r.id)).forEach(r => notices.dismiss(r.id))
        later = later.filter(l => l.words || on.includes(l.id))
    }
    function hush(id) { if (ringing.some(r => r.id === id)) hushed(id); ringing = ringing.filter(r => r.id !== id); if (!ringing.length) player.running = false }
    function open() { Quickshell.execDetached([bin, "app", "clock"]) }

    Timer { id: wake; onTriggered: root.check() }
    Timer {
        interval: 5000; repeat: true; running: root.ringing.length > 0
        onTriggered: root.ringing.filter(r => Date.now() > r.until).forEach(r => root.hush(r.id))      // the notification stays, muted
    }
    Connections { target: root.clock; function onDateChanged() { root.check() } }
    Process {
        id: player
        readonly property string tune: root.ringing.length ? root.ringing[root.ringing.length - 1].sound : ""
        onTuneChanged: if (tune) running = Sound.able
        command: Sound.command(tune || "alarm")
        onExited: if (root.ringing.length) again.start()
    }
    Timer { id: again; interval: 400; onTriggered: if (root.ringing.length) player.running = Sound.able }

    FileView {
        id: file
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { root.data = JSON.parse(text() || "{}") } catch (e) { return } root.settle(); root.check() }
    }
    readonly property string path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/clock.json"
    Process {
        running: true
        command: ["sh", "-c", 'mkdir -p "$(dirname "$1")"; [ -e "$1" ] || echo "{}" >"$1"', "sh", root.path]
        onExited: file.path = root.path
    }
}
