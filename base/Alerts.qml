// What happens to the computer, for a theme that wants to announce it in its own way (`"draws": ["alerts"]`): the charger, the battery,
// the network, what is plugged in, the heat, the disk. One at a time, and those of the same family replace each other. Nothing is said of
// how things already were when starting or waking up. Without such a theme, nothing here runs.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var system
    required property var clock
    required property string bin
    property bool wanted: false
    property int lasts: 3800             // how long each one stays, in milliseconds; the view may change it

    // {id, kind, tone ("good", "info", "warn" or "urgent"), level (0 to 1; -1, none), name, opens, stays, and what each kind adds}
    property var current: null
    property var queue: []
    property int count: 0
    signal posted(var alert)
    readonly property var families: ({plugged: "charger", unplugged: "charger", device: "device", deviceGone: "device", offline: "network", online: "network", drive: "drive", driveSafe: "drive", driveGone: "drive", drivePulled: "drive"})
    function family(a) { return families[a.kind] ?? a.kind }
    function post(kind, tone, more) {
        const a = Object.assign({id: ++count, kind: kind, tone: tone, level: -1, name: "", opens: false, stays: false, at: Date.now()}, more)
        const same = current && family(current) === family(a)
        queue = queue.filter(q => family(q) !== family(a))
        if (!current || same) current = a
        else if (tone === "urgent") { queue = [current].concat(queue); current = a }
        else queue = queue.concat([a])
        if (current === a) hold.restart()
        posted(a)
    }
    function next() { current = queue[0] ?? null; queue = queue.slice(1); if (current) hold.restart() }
    function dismiss() { next() }
    function act() { const a = current; if (a?.kind.startsWith("drive") && a.opens) Quickshell.execDetached([bin, "app", "files"]); next() }
    function clear(...kinds) { queue = queue.filter(q => !kinds.includes(q.kind)); if (current && kinds.includes(current.kind)) next() }
    Timer { id: hold; interval: root.lasts; onTriggered: if (!root.current?.stays) root.next() }
    onWantedChanged: { settled = false; current = null; queue = []; if (wanted) settle.restart(); else settle.stop() }

    // ── when it has just started or woken up, what comes and goes is not news ──
    property bool settled: false
    Timer { id: settle; interval: 4000; onTriggered: { root.battery = root.power(); root.around = root.near(); root.outputName = root.output()?.name ?? ""; root.settled = true; root.checkBattery() } }
    property double tick: Date.now()
    property double woke: 0
    Connections { target: root.clock; enabled: root.wanted; function onDateChanged() { root.awake() } }
    function awake() { const now = Date.now(); if (now - tick > 90000) woke = now; tick = now }        // the clock jumped: it was asleep
    function calm() { awake(); return settled && Date.now() - woke > 25000 }

    // ── the charger and the battery ──
    property var battery: null
    property int warned: 100
    property bool full: false
    readonly property var cell: system.battery
    function power() { return {charging: cell.charging, level: cell.level} }
    function charge() { return {level: cell.level, left: cell.left, stops: cell.stops ?? 1, filling: cell.filling} }
    readonly property string pulse: wanted && settled && cell.present ? cell.charging + " " + Math.round(cell.level * 100) : ""
    onPulseChanged: if (pulse) Qt.callLater(checkBattery)
    function checkBattery() {
        if (!wanted || !settled || !cell.present) return
        const was = battery, percent = Math.round(cell.level * 100)
        battery = power()
        if (was.charging !== cell.charging) {
            if (cell.charging) { warned = 100; clear("critical", "lower", "low"); post("plugged", "good", charge()) }
            else { full = false; post("unplugged", "info", charge()) }
        }
        if (cell.charging) { if (percent >= 100 && !full) { full = true; if (was.level < cell.level) post("full", "good", {level: 1}) } return }
        const to = percent <= 0 ? 100 : percent <= 5 ? 5 : percent <= 10 ? 10 : percent <= 20 ? 20 : 100
        if (to < warned) { warned = to; post(({5: "critical", 10: "lower", 20: "low"})[to], to === 5 ? "urgent" : "warn", Object.assign(charge(), {stays: to === 5})) }
    }

    // ── Bluetooth ──
    property var around: ({})
    property var drained: []
    function near() { const all = {}; for (const d of system.bluetooth.connected ?? []) all[d.id] = d; return all }
    readonly property var devices: wanted ? system.bluetooth.connected : []
    onDevicesChanged: if (settled) Qt.callLater(checkDevices)
    function checkDevices() {
        const was = around, now = near(), quiet = !calm()
        around = now
        for (const id in now) {
            const d = now[id]
            if (!was[id] && !quiet) post("device", "good", {name: d.name, level: d.battery})
            if (d.battery > .3) drained = drained.filter(x => x !== id)
            if (d.battery >= 0 && d.battery <= .15 && !drained.includes(id)) { drained = drained.concat([id]); post("deviceLow", "warn", {name: d.name, level: d.battery}) }
        }
        for (const id in was) if (!now[id]) { drained = drained.filter(x => x !== id); if (!quiet) post("deviceGone", "info", {name: was[id].name}) }
    }

    // ── the network: lost for a few seconds, and back ──
    property bool lost: false
    readonly property bool linked: system.network.connected
    onLinkedChanged: {
        if (!wanted) return
        if (!linked) { if (calm()) missing.restart(); return }
        missing.stop()
        if (lost) { lost = false; clear("offline"); Qt.callLater(() => post("online", "good", {name: system.network.wired ? "" : system.network.name, wired: system.network.wired})) }
    }
    Timer { id: missing; interval: 6000; onTriggered: if (!root.linked && root.calm()) { root.lost = true; root.post("offline", "warn") } }

    // ── where the sound comes out. If a device has just come or gone, its own alert says so ──
    property string outputName: ""
    function output() { return (system.sound.outputs ?? []).find(o => o.current) ?? null }
    readonly property string speaker: wanted ? output()?.name ?? "" : ""
    onSpeakerChanged: if (settled) turned.restart()
    Timer {
        id: turned
        interval: 1500
        onTriggered: {
            const name = root.speaker
            if (!name || name === root.outputName || !root.calm()) { root.outputName = name || root.outputName; return }
            root.outputName = name
            const near = [root.current].concat(root.queue).find(q => q && root.family(q) === "device" && Date.now() - q.at < 10000)
            if (!near) return root.post("output", "info", {name: name})
            const more = Object.assign({}, near, {output: name})
            if (root.current?.id === near.id) root.current = more; else root.queue = root.queue.map(q => q.id === near.id ? more : q)
        }
    }

    // ── the heat and the disks: `nakar service` looks at them ──
    readonly property var warnings: wanted ? system.warnings ?? ({}) : ({})
    property bool hot: false
    property var tight: ({})
    onWarningsChanged: if (settled) Qt.callLater(checkWarnings)
    onSettledChanged: if (settled) Qt.callLater(checkWarnings)
    function checkWarnings() {
        const degrees = warnings.hot ?? 0, now = {}
        if (degrees > 0 && !hot) post("hot", "warn", {degrees: degrees})
        hot = degrees > 0
        for (const d of warnings.disks ?? []) { now[d.path] = d.level; if (!tight[d.path] || d.level < tight[d.path]) post("disk", "warn", {path: d.path, free: d.free, size: d.size, almost: d.level === 5}) }
        tight = now
    }

    // ── USB sticks and cards ──
    function drive(e) {
        if (!settled) return
        const name = String(e.label ?? "")
        if (e.ev === "add") post("drive", "good", {name: name, opens: true})
        else if (e.ev === "safe") post("driveSafe", "good", {name: name})
        else if (e.ev === "gone") post("driveGone", "info", {name: name})
        else if (e.ev === "pulled") post("drivePulled", "warn", {name: name})
    }
    Process {
        id: drives
        running: root.wanted
        command: [root.bin, "watcher", "usb"]
        stdout: SplitParser { onRead: line => { try { root.drive(JSON.parse(line)) } catch (e) {} } }
        onExited: if (root.wanted) again.start()
    }
    Timer { id: again; interval: 5000; onTriggered: drives.running = Qt.binding(() => root.wanted) }
    function status() { return {current: current, queue: queue.map(q => q.kind), settled: settled} }
}
