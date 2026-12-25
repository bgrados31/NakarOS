// The person's events, with their reminders, and the public holidays of their country. Kept in `agenda.json`.
// An event: {id, date: "2026-10-11", time: "14:30" ("", all day), title, remind (minutes before; -1, never; one that lasts all day begins at 9:00), repeat: "", "week", "month" or "year"}.
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Hours
import Nakar.Parts

Scope {
    id: root
    required property var notices
    required property var clock
    property var data: ({})
    property bool ready: false
    readonly property var events: data.events || []
    signal reminded(var event, string words)
    signal openRequested()               // the person clicked a reminder

    // ── events ──
    function key(d) { return Holidays.key(d) }
    function day(k) { const p = String(k).split("-"); return new Date(+p[0], p[1] - 1, +p[2]) }
    function falls(ev, d) {
        const from = day(ev.date), end = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate()
        if (!ev.repeat || d < from) return ev.date === key(d)
        if (ev.repeat === "week") return d.getDay() === from.getDay()
        // the 31st, or 29 February, is the last day of a shorter month
        return d.getDate() === Math.min(from.getDate(), end) && (ev.repeat === "month" || d.getMonth() === from.getMonth())
    }
    function on(d) {
        const at = new Date(d.getFullYear(), d.getMonth(), d.getDate())
        return events.filter(ev => falls(ev, at)).sort((a, b) => (a.time || "").localeCompare(b.time || "") || a.title.localeCompare(b.title))
    }
    function starts(ev, d) { const t = (ev.time || "09:00").split(":"); return new Date(d.getFullYear(), d.getMonth(), d.getDate(), +t[0], +t[1]) }
    // Without `id` it is a new one. Answers its id, or "" if something is missing
    function save(ev) {
        const it = Object.assign({id: "", date: "", time: "", title: "", remind: -1, repeat: ""}, ev)
        it.title = String(it.title).trim()
        if (!it.title || !/^\d{4}-\d\d-\d\d$/.test(it.date) || it.time && !/^([01]\d|2[0-3]):[0-5]\d$/.test(it.time)) return ""
        if (!it.id) it.id = Date.now().toString(36) + Math.floor(Math.random() * 1296).toString(36)
        // moved to another time it may be told again, but what was already due is not
        write({events: events.filter(o => o.id !== it.id).concat([it]), told: told.filter(t => !t.startsWith(it.id + "@")).concat(due(it, Date.now()).map(o => o.mark))})
        return it.id
    }
    function remove(id) { write({events: events.filter(o => o.id !== id), told: told.filter(t => !t.startsWith(id + "@"))}); notices.dismiss("event-" + id) }

    // ── holidays ──
    readonly property string country: data.country || "auto"          // "auto", two letters, or "none"
    readonly property string local: Holidays.ofZone(Quickshell.env("TZ")) || zone || Holidays.ofLanguage(Quickshell.env("LC_TIME") || Quickshell.env("LANG"))
    readonly property string place: country === "auto" ? local : Holidays.known(country) ? country : ""     // the one in use, or ""
    readonly property var countries: Holidays.COUNTRIES.map(c => ({code: c, name: Holidays.name(c)}))
    property string zone: ""
    property var years: ({})
    onPlaceChanged: years = {}
    function choose(code) { write({country: Holidays.known(code) || code === "none" ? code : "auto"}) }
    function yearOf(y) { return years[y] || (years[y] = Holidays.year(y, place)) }
    function holiday(d) { place; return yearOf(d.getFullYear())[key(d)] || "" }                             // its name, or ""
    function holidays(y, month) {                                                                          // of a month (0, January): [{date, name}]
        place
        const all = yearOf(y), start = key(new Date(y, month, 1)).slice(0, 8)
        return Object.keys(all).filter(k => k.startsWith(start)).sort().map(k => ({date: day(k), name: all[k]}))
    }

    // ── reminders: looked at every minute, with the clock ──
    readonly property var told: data.told || []
    property var later: []               // "in 10 minutes": {at, ev, start}
    // Those whose moment has come: yesterday's, today's or tomorrow's, because the notice is a day before at most
    function due(ev, now) {
        const out = [], d = new Date(now)
        if (ev.remind >= 0) for (let i = -1; i <= 1; i++) {
            const at = new Date(d.getFullYear(), d.getMonth(), d.getDate() + i), start = starts(ev, at)
            if (falls(ev, at) && start.getTime() - ev.remind * 60000 <= now) out.push({mark: ev.id + "@" + key(at), start: start})
        }
        return out
    }
    function check() {
        if (!ready) return
        const now = Date.now(), fresh = []
        for (const ev of events) for (const o of due(ev, now)) if (!told.includes(o.mark)) {
            fresh.push(o.mark)
            if (now - o.start.getTime() < 7200000 || !ev.time && key(o.start) === key(new Date(now))) tell(ev, o.start)     // what began long ago, with the computer off, is over
        }
        if (fresh.length) write({told: told.concat(fresh).slice(-200)})
        const ripe = later.filter(l => l.at <= now)
        if (ripe.length) { later = later.filter(l => l.at > now); ripe.forEach(l => tell(l.ev, l.start)) }
    }
    function when(ev, start) {
        const now = new Date(), days = Math.round((day(key(start)) - day(key(now))) / 86400000), mins = Math.round((start - now) / 60000), time = LocalTime.time(start)
        const name = days === 0 ? qsTr("Today") : days === 1 ? qsTr("Tomorrow") : days === -1 ? qsTr("Yesterday") : Qt.locale().toString(start, qsTr("dddd, MMMM d"))
        if (!ev.time) return qsTr("%1, all day").arg(name)
        if (mins > 0 && mins < 60) return qsTr("In %1 min, at %2").arg(mins).arg(time)
        if (mins <= 0 && mins > -120) return mins > -2 ? qsTr("Now") : qsTr("It was at %1").arg(time)
        return qsTr("%1 at %2").arg(name).arg(time)
    }
    function tell(ev, start) {
        const words = when(ev, start)
        Sound.play("notice")
        notices.raise({id: "event-" + ev.id, app: qsTr("Calendar"), icon: "x-office-calendar", title: ev.title, body: words, urgent: true, actions: [{id: "done", text: qsTr("Done")}, {id: "later", text: qsTr("In 10 minutes")}]}, key => {
            if (key === "later") later = later.concat([{at: Date.now() + 600000, ev: ev, start: start}])
            else if (key === "default") openRequested()
        })
        reminded(ev, words)
    }
    Connections { target: root.clock; function onDateChanged() { root.check() } }

    function write(changes) { data = Object.assign({}, data, changes); file.setText(JSON.stringify(data, null, 1) + "\n") }
    readonly property string path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/agenda.json"
    FileView {
        id: file
        printErrors: false; watchChanges: true; atomicWrites: true
        onFileChanged: reload()
        onLoaded: { try { root.data = JSON.parse(text() || "{}") } catch (e) { return } root.ready = true; root.check() }
    }
    Process {
        running: true
        command: ["sh", "-c", 'mkdir -p "$(dirname "$1")"; [ -e "$1" ] || echo "{}" >"$1"', "sh", root.path]
        onExited: file.path = root.path
    }
    Process {
        id: where
        running: true
        command: ["readlink", "-f", "/etc/localtime"]
        stdout: StdioCollector { onStreamFinished: root.zone = Holidays.ofZone(text) }
    }
    FileView { path: "/etc/localtime"; preload: false; printErrors: false; watchChanges: true; onFileChanged: where.running = true }
}
