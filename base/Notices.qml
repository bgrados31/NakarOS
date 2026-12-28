// App notifications. Kept until the user dismisses them; new ones pop up briefly.
// Obeys `notifications.json` via `prefs`: Do not disturb, schedule, fullscreen, position, duration, per-app rules, and sounds.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Notifications

Scope {
    id: root
    required property bool active        // with a theme that draws the whole desktop, it receives them
    property var prefs: null
    property var clock: null
    property var windows: null
    property var desktops: null
    property var apps: null
    property var quiets: []              // what the theme already tells in its own way: "battery"
    property var list: []                // newest to oldest: {id, app, appId, icon, title, body, image, time, urgent, actions, reply, sound, ms (how long it pops up; 0 until it is answered)}
    property var fresh: []               // currently popping up
    property int atOnce: 3               // how many of them; the view may change it
    readonly property int count: list.length
    property bool manualQuiet: false     // manual state in state/nakar/notices
    readonly property var cfg: prefs ? prefs.notifications : ({
        dnd: false, scheduleEnabled: false, scheduleFrom: "22:00", scheduleTo: "08:00",
        dndFullscreen: true, position: "topRight", timeoutSec: 5, sounds: true, appRules: ({})
    })
    readonly property bool inSchedule: {
        if (!cfg.scheduleEnabled || !clock || !clock.date) return false
        const mins = clock.date.getHours() * 60 + clock.date.getMinutes()
        const parse = s => { const p = String(s || "00:00").split(":"); return Number(p[0]) * 60 + Number(p[1]) }
        const from = parse(cfg.scheduleFrom)
        const to = parse(cfg.scheduleTo)
        if (from === to) return false
        return from < to ? (mins >= from && mins < to) : (mins >= from || mins < to)
    }
    readonly property bool anyFullscreen: {
        if (cfg.dndFullscreen !== true || !windows || !windows.list) return false
        const curDesk = desktops ? desktops.current : ""
        return windows.list.some(w =>
            w.fullscreen && !w.minimized &&
            (w.active || w.allDesktops || !curDesk || !(w.desktops && w.desktops.length) || w.desktops.includes(curDesk))
        )
    }
    readonly property bool quiet: manualQuiet || cfg.dnd === true || inSchedule || anyFullscreen
    readonly property string position: cfg.position || "topRight"
    readonly property int timeoutMs: Math.max(2000, Math.min(20000, (Number(cfg.timeoutSec) || 5) * 1000))
    readonly property bool sounds: cfg.sounds !== false

    property int unseen: 0
    property var live: ({})              // id → the real notification
    property var mine: ({})              // id → who to reply to, for the desktop's own notifications
    function find(id) { return live[id] ?? null }
    function dismiss(id) { const n = find(id); drop(id); n?.dismiss() }
    function clear() { for (const it of list.slice()) dismiss(it.id) }
    function hide(id) { fresh = fresh.filter(it => it.id !== id) }
    // A desktop notification (an alarm): {id, title, body, urgent, actions}. `answer` receives the clicked button, "default" or "closed"
    function raise(it, answer) {
        const full = Object.assign({app: qsTr("Clock"), appId: "org.nakar.clock", icon: "org.nakar.clock", image: "", time: Date.now(), main: true, reply: false, sound: false, urgent: false, own: true, ms: it.urgent ? 0 : timeoutMs}, it)
        mine[it.id] = answer
        list = [full].concat(list.filter(o => o.id !== it.id)); unseen++
        if (!quiet || full.urgent) fresh = [full].concat(fresh.filter(o => o.id !== it.id)).slice(0, atOnce)
        if (!full.urgent) waits.values = waits.values.filter(t => t.id !== it.id).concat([{id: it.id, ms: timeoutMs}])
    }
    function act(id, key) { const own = mine[id]; if (own) { delete mine[id]; drop(id); return own(key) } const a = find(id)?.actions.find(a => a.identifier === key); hide(id); if (a) a.invoke(); if (!find(id)?.resident) dismiss(id) }
    function answer(id, text) { find(id)?.sendInlineReply(text); dismiss(id) }
    // A click on one: what the app wants or, if it did not say, the app itself: its window, or it starts
    function sender(it) { return it && !it.own && it.appId && apps ? apps.entry(it.appId) : null }
    function opens(it) { return it?.main === true || sender(it) !== null }
    function open(id) {
        const it = list.find(i => i.id === id) ?? fresh.find(i => i.id === id), entry = it?.main ? null : sender(it)
        if (it?.main) return act(id, "default")
        if (!entry) return hide(id)
        const w = apps.info(apps.key(entry.id)).windows
        if (w.length) windows.activate((windows.mru.find(m => w.some(x => x.uuid === m.uuid)) ?? w[0]).row); else apps.launch(entry)
        dismiss(id)
    }
    function seen() { unseen = 0; fresh = [] }
    // Silence, for as long as the person says or until it is turned off
    property double until: 0             // when a silence with an end is over, in milliseconds
    function setQuiet(on, end) { manualQuiet = on; until = on ? end ?? 0 : 0; keep.setText(JSON.stringify({quiet: on, until: until})); if (on) fresh = fresh.filter(it => it.urgent) }
    function quietFor(minutes) { setQuiet(true, Date.now() + minutes * 60000) }
    function quietTomorrow() { const d = new Date(); d.setDate(d.getDate() + 1); d.setHours(8, 0, 0, 0); setQuiet(true, d.getTime()) }
    Timer { interval: 20000; repeat: true; triggeredOnStart: true; running: root.manualQuiet && root.until > 0; onTriggered: if (Date.now() >= root.until) root.setQuiet(false) }
    // An app that does not pop up nor sound: what it sends goes straight to the list
    readonly property var silent: Object.keys(cfg.appRules ?? {}).filter(id => cfg.appRules[id].popup === false)
    function silence(appId, on) { rules.next = JSON.stringify({app: {id: appId.replace(/\.desktop$/, ""), popup: !on}}); rules.running = true }
    Process {
        id: rules
        property string next: ""
        command: [Quickshell.env("NAKAR_BIN") || "nakar", "settings", "notifications", "apply"]; stdinEnabled: true
        onStarted: write(next + "\n")
    }
    function drop(id) { list = list.filter(it => it.id !== id); hide(id); delete live[id]; const own = mine[id]; if (own) { delete mine[id]; own("closed") } }
    function plain(html) { return html.replace(/<br\s*\/?>/gi, "\n").replace(/<[^>]*>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;|&apos;/g, "'").replace(/&amp;/g, "&").trim() }
    function appRuleFor(n, entry) {
        const rules = cfg.appRules || {}
        const keys = [entry?.id, n.desktopEntry, n.appName].filter(k => k && typeof k === "string")
        for (const k of keys) {
            const clean = k.replace(/\.desktop$/, "")
            if (rules[clean]) return rules[clean]
            if (rules[k]) return rules[k]
        }
        return null
    }
    // Each kind sounds different: a message, something finished, an error; everything else uses the default sound
    property string lastSound: ""
    function soundFor(n, entry) {
        const kind = String(n.hints?.category ?? ""), name = String(n.hints?.["sound-name"] ?? "")
        if (n.urgency === NotificationUrgency.Critical || /error/.test(kind) || /error|warning/.test(name)) return "error"
        if (/complete/.test(kind) || /complete/.test(name)) return "done"
        if (/^(im|email|call)\b/.test(kind) || /message/.test(name) || (entry?.categories ?? []).some(c => ["InstantMessaging", "Chat", "Email"].includes(c))) return "message"      // untranslated
        return "notice"
    }
    function take(n) {
        if (quiets.includes(n.hints?.["x-nakar-kind"])) return
        n.tracked = true
        const entry = DesktopEntries.heuristicLookup(n.desktopEntry || n.appName)
        const rule = appRuleFor(n, entry)
        if (rule && rule.enabled === false) {
            n.dismiss()
            return
        }
        const calm = rule?.popup === false && n.urgency !== NotificationUrgency.Critical
        const wantSound = sounds && (!rule || rule.sound !== false) && n.hints?.["suppress-sound"] !== true
        const it = {
            id: n.id,
            app: entry?.name || n.appName || qsTr("Notification"),
            appId: entry?.id || n.desktopEntry || n.appName || "",
            icon: n.appIcon || entry?.icon || "",
            title: plain(n.summary),
            body: plain(n.body),
            image: n.image,
            time: Date.now(),
            urgent: n.urgency === NotificationUrgency.Critical,
            main: n.actions.some(a => a.identifier === "default"),
            actions: n.actions.filter(a => a.identifier !== "default").map(a => ({id: a.identifier, text: a.text})),
            reply: n.hasInlineReply,
            sound: wantSound,
            ms: n.urgency === NotificationUrgency.Critical ? 0 : n.expireTimeout > 0 ? Math.max(2000, n.expireTimeout) : timeoutMs
        }
        live[n.id] = n
        n.closed.connect(() => root.drop(n.id))
        const same = o => o.old && o.appId === it.appId && o.title === it.title && o.body === it.body
        const kept = list.find(same)       // it was here before the desktop started again: neither new nor worth popping up
        if (kept) it.time = kept.time
        const rest = list.filter(o => o.id !== it.id && !same(o))
        if (!n.transient) { list = [it].concat(rest).sort((a, b) => b.time - a.time).slice(0, 100); if (!kept && (!rest.length || rest.length === list.length - 1)) unseen++ }
        if (!kept && !calm && (!quiet || it.urgent)) {
            // Somebody who keeps writing: the last message takes the place of the one before, unless the person is with it. The list has them all
            const goes = o => o.id === it.id || !held && o.appId === it.appId && o.title === it.title && (!o.urgent || it.urgent)
            fresh = [it].concat(fresh.filter(o => !goes(o))).slice(0, atOnce)
            if (it.ms) waits.values = waits.values.filter(t => t.id !== it.id).concat([{id: it.id, ms: it.ms}])
            if (wantSound) { lastSound = soundFor(n, entry); Sound.play(lastSound) }
        }
    }
    onQuietChanged: if (quiet) fresh = fresh.filter(it => it.urgent)
    property bool held: false            // the pointer is over them: they wait, and then go on with the time they had left
    Instantiator {
        id: timers
        model: ScriptModel { id: waits }
        Timer {
            id: timer
            required property var modelData
            property real end: Date.now() + modelData.ms
            property real left: modelData.ms
            readonly property bool held: root.held
            onHeldChanged: if (held) { stop(); left = Math.max(400, end - Date.now()) } else { end = Date.now() + left; interval = left; start() }
            Component.onCompleted: { interval = left; if (!held) start() }
            onTriggered: { const id = modelData.id; root.hide(id); waits.values = waits.values.filter(t => t.id !== id) }
        }
    }
    FileView {
        id: keep
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/notices"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { const s = JSON.parse(text()); root.until = s.until ?? 0; root.manualQuiet = s.quiet === true } catch (e) {} }
    }
    // The list, for after a restart: without what only the app that sent it could do
    FileView {
        id: past
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/notices-list.json"
        printErrors: false; blockLoading: true; atomicWrites: true
        onLoaded: {
            let s = {}; try { s = JSON.parse(text()) } catch (e) {}
            const were = (s.list ?? []).filter(it => !root.list.some(o => o.id === it.id)).map(it => Object.assign({appId: "", icon: "", image: "", body: "", main: false, reply: false, sound: false, actions: []}, it, {old: true}))
            root.list = root.list.concat(were); root.unseen += Math.min(s.unseen ?? 0, were.length)
        }
    }
    readonly property string worth: JSON.stringify({unseen: unseen, list: list.filter(it => !it.own).slice(0, 50).map(it => ({id: it.old ? it.id : "old-" + it.time + "-" + it.id, app: it.app, appId: it.appId, icon: it.icon, title: it.title, body: it.body, time: it.time, urgent: it.urgent}))})
    onWorthChanged: save.restart()
    Timer { id: save; interval: 1000; onTriggered: past.setText(root.worth) }
    LazyLoader {
        active: root.active
        NotificationServer {
            keepOnReload: true; persistenceSupported: true; bodySupported: true; bodyMarkupSupported: false
            actionsSupported: true; imageSupported: true; inlineReplySupported: true
            onNotification: n => root.take(n)
        }
    }
}
