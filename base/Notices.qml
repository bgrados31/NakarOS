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
    property var list: []                // newest to oldest: {id, app, appId, icon, title, body, image, time, urgent, actions, reply, sound}
    property var fresh: []               // currently popping up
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
        const full = Object.assign({app: qsTr("Clock"), appId: "org.nakar.clock", icon: "org.nakar.clock", image: "", time: Date.now(), main: true, reply: false, sound: false, own: true}, it)
        mine[it.id] = answer
        list = [full].concat(list.filter(o => o.id !== it.id)); unseen++
        if (!quiet || full.urgent) fresh = [full].concat(fresh.filter(o => o.id !== it.id)).slice(0, 3)
        if (!full.urgent) timers.model = timers.model.filter(t => t.id !== it.id).concat([{id: it.id, ms: timeoutMs}])
    }
    function act(id, key) { const own = mine[id]; if (own) { delete mine[id]; drop(id); return own(key) } const a = find(id)?.actions.find(a => a.identifier === key); hide(id); if (a) a.invoke(); if (!find(id)?.resident) dismiss(id) }
    function answer(id, text) { find(id)?.sendInlineReply(text); dismiss(id) }
    function open(id) { const it = list.find(i => i.id === id); if (it?.main) act(id, "default"); else hide(id) }
    function seen() { unseen = 0; fresh = [] }
    function setQuiet(on) { manualQuiet = on; keep.setText(JSON.stringify({quiet: on})); if (on) fresh = fresh.filter(it => it.urgent) }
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
        n.tracked = true
        const entry = DesktopEntries.heuristicLookup(n.desktopEntry || n.appName)
        const rule = appRuleFor(n, entry)
        if (rule && rule.enabled === false) {
            n.dismiss()
            return
        }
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
            sound: wantSound
        }
        live[n.id] = n
        n.closed.connect(() => root.drop(n.id))
        const rest = list.filter(o => o.id !== it.id)
        if (!n.transient) { list = [it].concat(rest).slice(0, 100); if (!rest.length || rest.length === list.length - 1) unseen++ }
        if (!quiet || it.urgent) {
            fresh = [it].concat(fresh.filter(o => o.id !== it.id)).slice(0, 3)
            if (!it.urgent) {
                const ms = n.expireTimeout > 0 ? Math.max(2000, n.expireTimeout) : root.timeoutMs
                timers.model = timers.model.filter(t => t.id !== it.id).concat([{id: it.id, ms: ms}])
            }
            if (wantSound) { lastSound = soundFor(n, entry); Sound.play(lastSound) }
        }
    }
    onQuietChanged: if (quiet) fresh = fresh.filter(it => it.urgent)
    property bool held: false            // pointer is hovering over it: do not dismiss
    Instantiator {
        id: timers
        model: []
        Timer { required property var modelData; interval: modelData.ms; running: !root.held; onTriggered: { const id = modelData.id; root.hide(id); timers.model = timers.model.filter(t => t.id !== id) } }
    }
    FileView {
        id: keep
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/notices"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { root.manualQuiet = JSON.parse(text()).quiet === true } catch (e) {} }
    }
    LazyLoader {
        active: root.active
        NotificationServer {
            keepOnReload: true; persistenceSupported: true; bodySupported: true; bodyMarkupSupported: false
            actionsSupported: true; imageSupported: true; inlineReplySupported: true
            onNotification: n => root.take(n)
        }
    }
}
