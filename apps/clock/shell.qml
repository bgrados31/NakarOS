//@ pragma AppId org.nakar.clock
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Hours
import "nacre" as Nacre

// Clock (`nakar app clock [alarmas|temporizador|cronometro]`). Set and view here; rings on the desktop (base/Alarms.qml),
// which reads the same file, so this window can be closed.
AppWindow {
    id: win
    title: qsTr("Clock")
    implicitWidth: 860; implicitHeight: 620
    minimumSize: Qt.size(300, 260)

    readonly property var pages: ["alarmList", "timer", "stopwatch"]
    property string page: "alarmList"
    property bool ready: false
    property double now: Date.now()
    readonly property alias saved: saved
    readonly property var alarms: saved.alarmList.slice().sort((a, b) => a.hour.localeCompare(b.hour))
    readonly property var timers: saved.timerList
    readonly property var watch: saved.stopwatch
    readonly property var upcoming: Hours.first(alarms, now)
    readonly property bool counting: timers.some(t => t.end > now)

    function newId() { return Date.now().toString(36) + Math.floor(Math.random() * 1296).toString(36); }
    function put(list, it) { return list.some(x => x.id === it.id) ? list.map(x => x.id === it.id ? it : x) : list.concat([it]); }

    // ---- Alarms ----
    // `from` records when it was set: a one-off alarm rings the first time after that, then stops
    function saveAlarm(a) { now = Date.now(); saved.alarmList = put(saved.alarmList, Object.assign({ id: newId(), hour: "07:00", days: [], name: "" }, a, { on: a.on !== false, from: now })); }
    function removeAlarm(id) { saved.alarmList = saved.alarmList.filter(a => a.id !== id); }
    function alive(a) { return Hours.next(a, now) > 0; }                 // a one-off alarm that already rang appears off
    function toggleAlarm(a) { saveAlarm(Object.assign({}, a, { on: !alive(a) })); }
    function until(ms) {
        const m = Math.ceil((ms - now) / 60000), h = Math.floor(m / 60), d = Math.floor(h / 24);
        return d > 0 ? (d === 1 ? qsTr("Rings in 1 day and %1 h").arg(h % 24) : qsTr("Rings in %1 days and %2 h").arg(d).arg(h % 24))
            : h > 0 ? qsTr("Rings in %1 h %2 min").arg(h).arg(m % 60) : qsTr("Rings in %1 min").arg(Math.max(1, m));
    }
    function daysText(days) {
        const d = (days || []).slice().sort(), k = d.join("");
        if (!k) return qsTr("Once");
        if (k === "0123456") return qsTr("Every day");
        if (k === "12345") return qsTr("Monday to Friday");
        if (k === "06") return qsTr("Weekends");
        const loc = Qt.locale();
        return [1, 2, 3, 4, 5, 6, 0].filter(x => d.includes(x)).map(x => loc.dayName(x, d.length === 1 ? Locale.LongFormat : Locale.ShortFormat).replace(".", "")).join(", ").replace(/^./, c => c.toUpperCase());
    }

    // ---- Timers ---- { id, name, total, end (when it ends; 0 if paused), remains (when paused, remaining time) }
    function startTimer(ms, name) { now = Date.now(); if (ms > 0) saved.timerList = [{ id: newId(), name: name || "", total: ms, end: now + ms, remains: 0 }].concat(timers).slice(0, 12); }
    function changeTimer(id, fn) { now = Date.now(); saved.timerList = timers.map(t => t.id === id ? Object.assign({}, t, fn(t)) : t); }
    function left(t) { return t.end ? Math.max(0, t.end - now) : t.remains; }
    function pauseTimer(id) { changeTimer(id, t => t.end > now ? { end: 0, remains: t.end - now } : { end: now + (t.remains || t.total), remains: 0 }); }
    function moreTimer(id) { changeTimer(id, t => t.end ? { end: Math.max(t.end, now) + 60000, total: Math.max(t.total, Math.max(t.end - now, 0) + 60000) } : { remains: t.remains + 60000, total: Math.max(t.total, t.remains + 60000) }); }
    function againTimer(id) { changeTimer(id, t => ({ end: now + t.total, remains: 0 })); }
    function removeTimer(id) { saved.timerList = timers.filter(t => t.id !== id); }

    // ---- Stopwatch ---- { from (when running, start time), before (elapsed before), turns: [timestamps] }
    readonly property bool running: !!watch.from
    readonly property double elapsed: (watch.before || 0) + (watch.from ? Math.max(0, now - watch.from) : 0)
    function startStop() { now = Date.now(); saved.stopwatch = running ? { from: 0, before: elapsed, turns: watch.turns || [] } : { from: now, before: watch.before || 0, turns: watch.turns || [] }; }
    function lap() { now = Date.now(); if (running) saved.stopwatch = Object.assign({}, watch, { turns: (watch.turns || []).concat([elapsed]).slice(-99) }); }
    function zero() { saved.stopwatch = { from: 0, before: 0, turns: [] }; }
    function exact(ms) { const t = Math.floor(ms / 100), s = Math.floor(t / 10), m = Math.floor(s / 60), h = Math.floor(m / 60); return (h ? h + ":" + Hours.two(m % 60) : m) + ":" + Hours.two(s % 60) + Qt.locale().decimalPoint + t % 10; }

    // Only ticks at the visible rate: tenths on the stopwatch, seconds on timers, otherwise every half minute
    Timer {
        readonly property bool fast: win.page === "stopwatch" && win.running
        interval: fast ? 100 : win.page === "timer" && win.counting ? 250 : 30000
        running: win.visible && !win.minimized; repeat: true; triggeredOnStart: true
        onTriggered: win.now = Date.now()
    }
    FileView {
        id: file
        path: (Quickshell.env("XDG_CONFIG_HOME") || win.homeDir + "/.config") + "/nakar/clock.json"
        blockLoading: true; atomicWrites: true; printErrors: false; watchChanges: true
        onFileChanged: reload()
        onAdapterUpdated: writeAdapter()
        onLoaded: win.ready = true
        onLoadFailed: win.ready = true
        JsonAdapter { id: saved; property var alarmList: []; property var timerList: []; property var reminders: []; property var stopwatch: ({}) }
    }

    IpcHandler {
        target: "clock"
        function open(page: string): void { if (win.pages.includes(page)) win.page = page; }
        function status(): string { return JSON.stringify({ page: win.page, alarmList: win.alarms.length, timerList: win.timers.length, runs: win.running, ready: win.ready }); }
    }
    Component.onCompleted: { const p = Quickshell.env("NAKAR_FILE") || ""; if (pages.includes(p)) page = p; }

    Shortcut { sequences: ["Ctrl+Tab", "Ctrl+PgDown"]; onActivated: win.page = win.pages[(win.pages.indexOf(win.page) + 1) % 3] }
    Shortcut { sequence: "Ctrl+PgUp"; onActivated: win.page = win.pages[(win.pages.indexOf(win.page) + 2) % 3] }
    Shortcut { sequence: "Ctrl+N"; onActivated: face.create() }
    Shortcut { sequence: "Space"; enabled: win.page === "stopwatch"; onActivated: win.startStop() }
    Shortcut { sequences: ["Return", "Enter"]; enabled: win.page === "stopwatch"; onActivated: win.lap() }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: win.quit() }

    Nacre.Face { id: face; app: win; anchors.fill: parent }
}
