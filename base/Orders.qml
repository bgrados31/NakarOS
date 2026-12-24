// Do what the user asks in plain words. `nakar understand` turns it into a command from a closed list and here it runs using the same
// helpers the views use; free text is never executed. Used by Nako, Console, and voice.
// ask(text, cb) → cb({ok, text, do, …}). Anything irreversible replies with `confirms: true` and waits for a "yes".
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    property var last: null
    property var pending: null               // waiting for a "yes": {run, text}
    property var missing: null               // missing a piece of info: {before, after}
    property var _queue: []
    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar"
    signal unknown(string text)              // not understood: in case an agent can help

    function ask(text, cb) {
        const clean = String(text || "").trim(), low = nakar.apps.fold(clean).replace(/[.!¡,]/g, "")
        if (!clean) return
        if (pending) {
            const p = pending
            pending = null
            if (/^(si|sip|dale|claro|ok|okay|hazlo|confirmo|yes|yep|sure|do it)\b/.test(low)) { if (p.later) return p.run(r => cb(Object.assign({do: "yes"}, r))); p.run(); return cb({ok: true, text: p.done || qsTr("Done"), do: "yes"}) }
            if (/^(no|nop|cancela|dejalo|mejor no|cancel)\b/.test(low)) return cb({ok: true, text: qsTr("OK, I'll leave it"), do: "no"})
        }
        let full = clean
        if (missing) { full = missing.before + clean + missing.after; missing = null }
        _queue.push({text: full, cb: cb})
        next()
    }
    function next() {
        if (proc.running || !_queue.length) return
        proc.job = _queue.shift()
        proc.command = [nakar.bin, "understand", proc.job.text]
        proc.running = true
    }
    Process {
        id: proc
        property var job: null
        stdout: StdioCollector { id: heard }
        onExited: {
            const j = job
            let o
            try { o = JSON.parse(heard.text) } catch (e) { o = {do: "nothing"} }
            job = null
            Qt.callLater(() => root.next())
            root.run(o, r => j.cb(Object.assign({do: o.do}, r)), j.text)
        }
    }

    function good(text, more) { return Object.assign({ok: true, text: text}, more) }
    function bad(text) { return {ok: false, text: text} }
    function percent(v) { return Math.round(v * 100) }
    function confirm(text, run, done) { pending = {run: run, done: done}; return {ok: true, text: text, confirms: true} }
    function confirmLater(text, run) { pending = {run: run, later: true}; return {ok: true, text: text, confirms: true} }
    function time(ms) { return Qt.formatTime(new Date(ms), Qt.locale().timeFormat(Locale.ShortFormat)) }
    function day(ms) {
        const d = new Date(ms), today = new Date(nakar.clock.date), gap = Math.round((new Date(d.getFullYear(), d.getMonth(), d.getDate()) - new Date(today.getFullYear(), today.getMonth(), today.getDate())) / 86400000)
        return gap === 0 ? qsTr("today") : gap === 1 ? qsTr("tomorrow") : gap < 7 ? Qt.locale().toString(d, "dddd") : Qt.locale().toString(d, "d MMM")    // untranslated
    }
    function length(ms) {
        const s = Math.round(ms / 1000), h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60
        return h ? (m ? qsTr("%1 h %2 min").arg(h).arg(m) : qsTr("%1 h").arg(h)) : m ? (s % 60 ? qsTr("%1 min %2 s").arg(m).arg(s % 60) : qsTr("%1 min").arg(m)) : qsTr("%1 s").arg(s)
    }
    function daysText(days) { return days.length === 7 ? qsTr("every day") : days.join("") === "12345" ? qsTr("Monday to Friday", "lowercase") : days.map(d => Qt.locale().dayName(d, Locale.LongFormat)).join(", ") }

    function run(o, cb, said) {
        const n = nakar, s = n.system, act = doing[o.do]
        if (act) { const r = act(o, n, s, cb); if (r) cb(r); return }
        unknown(o.text || said)
        cb(Object.assign(bad(qsTr("I can't do that yet")), {nothing: true}))
    }
    readonly property var doing: ({
        "call": () => good(qsTr("Yes?"), {call: true}),
        "stop": (o, n, s) => {
            if (n.alarms.ringing.length) { for (const r of n.alarms.ringing.slice()) n.notices.dismiss(r.id); return good(qsTr("Quiet now"), {stop: true}) }
            if (s.media.playing) { s.media.toggle(); return good(qsTr("Paused"), {stop: true}) }
            return good("", {stop: true})
        },
        "hour": () => good(qsTr("It's %1").arg(time(Date.now()))),
        "date": () => good(qsTr("Today is %1").arg(Qt.locale().toString(new Date(), Qt.locale().dateFormat(Locale.LongFormat)))),
        "calculate": o => good(o.text, {copy: o.copy}),

        // ── time ──
        "reminder": (o, n) => {
            const c = o.when, each = c.each ?? [], at = c.inside ? Date.now() + c.inside : c.at
            n.alarms.remind(o.text, at, c.hour ?? "", each)
            return good(each.length ? qsTr("I'll remind you %1 at %2").arg(daysText(each)).arg(c.hour) : c.inside && c.inside < 3600000 ? qsTr("I'll remind you in %1").arg(length(c.inside)) : qsTr("I'll remind you %1 at %2").arg(day(at)).arg(time(at)), {gesture: "jot"})
        },
        "alarm": (o, n) => {
            const c = o.when, each = c.each
            // An alarm without days rings the next time that hour comes around: if it is for another day, add it as a reminder
            if (!each.length && c.at - Date.now() > 86400000) { n.alarms.remind(o.name || qsTr("Alarm"), c.at); return good(qsTr("I'll let you know %1 at %2").arg(day(c.at)).arg(time(c.at)), {gesture: "jot"}) }
            n.alarms.addAlarm(c.hour, each, o.name)
            return good(each.length ? qsTr("Alarm at %1, %2").arg(c.hour).arg(daysText(each)) : qsTr("Alarm %1 at %2").arg(day(c.at)).arg(time(c.at)), {gesture: "jot"})
        },
        "timer": (o, n) => { n.alarms.addTimer(o.ms, o.name); return good(qsTr("Counting %1").arg(length(o.ms)), {gesture: "jot"}) },
        "time.remove": (o, n) => confirm(o.what === "alarmList" ? qsTr("Remove all alarms?") : o.what === "timerList" ? qsTr("Remove the timers?") : qsTr("Remove all reminders?"), () => n.alarms.clear(o.what), qsTr("Removed")),
        "time.show": (o, n) => {
            const a = n.alarms, now = Date.now()
            if (o.what === "alarmList") return good(a.upcoming ? qsTr("The next one rings %1 at %2").arg(day(a.upcoming.at)).arg(time(a.upcoming.at)) : qsTr("No alarms set"))
            if (o.what === "timerList") { const t = a.timers.filter(t => t.end > now).sort((x, y) => x.end - y.end)[0]; return good(t ? qsTr("%1 left").arg(length(t.end - now)) : qsTr("Nothing is running")) }
            const r = a.reminders.map(r => ({r: r, at: a.nextOf(r, now)})).filter(x => x.at).sort((x, y) => x.at - y.at)
            return good(r.length ? r.slice(0, 4).map(x => qsTr("%1, %2 at %3").arg(x.r.words).arg(day(x.at)).arg(time(x.at))).join("\n") : qsTr("I have nothing noted"))
        },
        "missing": o => {
            if (o.to === "note") { missing = {before: "anota ", after: ""}; return good(qsTr("What should I write down?"), {question: true}) }          // untranslated
            missing = o.to === "alarm" ? {before: "alarma ", after: ""} : {before: "recuérdame " + o.text + " ", after: ""}             // untranslated
            return good(o.to === "alarm" ? qsTr("At what time?") : qsTr("When should I remind you?"), {question: true})
        },
        "note": (o, n, s, cb) => { noter.save(o.text, ok => cb(ok ? good(qsTr("Noted"), {gesture: "jot"}) : bad(qsTr("I couldn't save the note")))) },

        // ── computer ──
        "volume": (o, n, s) => {
            if (!s.sound.present) return bad(qsTr("This computer has no sound"))
            const v = Math.max(0, Math.min(100, o.a ?? percent(s.sound.volume) + o.more))
            s.sound.setVolume(v / 100)
            return good(qsTr("Volume set to %1%").arg(v))
        },
        "volume.show": (o, n, s) => good(s.sound.muted ? qsTr("It's muted") : qsTr("Volume set to %1%").arg(percent(s.sound.volume))),
        "silence": (o, n, s) => { if (!s.sound.present) return bad(qsTr("This computer has no sound")); if (s.sound.muted !== o.on) s.sound.toggleMute(); return good(o.on ? qsTr("Muted") : qsTr("With audio")) },
        "microphone": (o, n, s) => { if (!s.sound.micPresent) return bad(qsTr("There's no microphone")); const on = o.on ?? s.sound.micMuted; if (s.sound.micMuted === on) s.sound.toggleMic(); return good(on ? qsTr("Microphone unmuted") : qsTr("Microphone muted")) },
        "brightness": (o, n, s) => {
            if (!s.brightness.present) return bad(qsTr("This screen's brightness can't be changed"))
            const v = Math.max(1, Math.min(100, o.a ?? percent(s.brightness.level) + o.more))
            s.brightness.set(v / 100)
            return good(qsTr("Brightness set to %1%").arg(v))
        },
        "brightness.show": (o, n, s) => good(qsTr("Brightness set to %1%").arg(percent(s.brightness.level))),
        "nightlight": (o, n, s) => { if (!s.night.present) return bad(qsTr("Night light isn't available here")); if (o.on === null || s.night.on !== o.on) s.night.toggle(); return good(o.on === false ? qsTr("Night light off") : qsTr("Night light on")) },
        "wifi": (o, n, s) => {
            if (!s.network.hasWifi) return bad(qsTr("This computer has no Wi-Fi"))
            if (o.on) { s.network.setWifi(true); return good(qsTr("Wi-Fi turned on")) }
            return confirm(qsTr("Turn off Wi-Fi? You'll lose internet"), () => s.network.setWifi(false), qsTr("Wi-Fi turned off"))
        },
        "wifi.show": (o, n, s) => good(s.network.connected ? (s.network.wired ? qsTr("Connected by cable") : qsTr("Connected to %1").arg(s.network.name)) : qsTr("No connection"), {sad: !s.network.connected}),
        "bluetooth": (o, n, s) => { if (!s.bluetooth.present) return bad(qsTr("This computer has no Bluetooth")); s.bluetooth.set(o.on); return good(o.on ? qsTr("Bluetooth on") : qsTr("Bluetooth is off")) },
        "battery": (o, n, s) => {
            const b = s.battery
            if (!b.present) return good(qsTr("This computer runs on mains power"))
            const p = percent(b.level)
            return good(b.charging ? (p >= 99 ? qsTr("Battery full") : qsTr("Battery at %1% and charging").arg(p)) : b.left > 0 ? qsTr("Battery at %1%, %2 left").arg(p).arg(length(b.left * 1000)) : qsTr("Battery at %1%").arg(p))
        },
        "disk": (o, n, s, cb) => { disk.cb = cb; disk.running = true },
        "mode": (o, n) => { n.mode.set(o.a); return good(o.a === "dark" ? qsTr("Dark mode enabled") : o.a === "light" ? qsTr("Light mode enabled") : qsTr("Auto mode enabled")) },
        "notices.hush": (o, n) => {
            n.notices.setQuiet(o.on)
            wakeNotices.stop()
            if (o.on && o.ms > 0) { wakeNotices.interval = Math.min(o.ms, 86400000); wakeNotices.start(); return good(qsTr("Do not disturb for %1").arg(length(o.ms))) }
            return good(o.on ? qsTr("Notifications silenced") : qsTr("Notifications are back"))
        },
        "background": (o, n) => { n.wallpaper.nextWallpaper(); return good(qsTr("Wallpaper changed")) },
        "capture": (o, n) => { if (o.what === "zone" || o.what === "record") n.capture(o.what); else n.captureDirect(o.what); return good("") },
        "session": (o, n, s) => {
            if (o.what === "lock") { s.session.go("lock"); return good("") }
            if (o.what === "suspend") return confirm(qsTr("Put the computer to sleep?"), () => s.session.go("suspend"), qsTr("See you soon"))
            n.show("session", o.what)          // log out, restart, and shut down: with a countdown and cancel button
            return good(qsTr("Confirm it on the screen"))
        },

        // ── music, windows, and apps ──
        "music": (o, n, s) => {
            const m = s.media
            if (!m.present) { if (o.what !== "resume") return bad(qsTr("Nothing is playing")); n.launch("music"); return good(qsTr("Opening Music")) }
            if (o.what === "next") m.next(); else if (o.what === "previous") m.previous(); else if (m.playing === (o.what === "pause")) m.toggle()
            return good(o.what === "pause" ? qsTr("Paused") : o.what === "resume" ? qsTr("Playing %1").arg(m.title) : o.what === "next" ? qsTr("Skipping to the next one") : qsTr("Going back to the previous one"))
        },
        "music.show": (o, n, s) => good(s.media.present ? (s.media.artist ? qsTr("%1, by %2").arg(s.media.title).arg(s.media.artist) : s.media.title) : qsTr("Nothing is playing")),
        "window": (o, n) => {
            const w = n.windows, open = w.list.filter(x => !x.minimized)
            if (o.what === "preview") { n.toggleOverview(); return good("") }
            if (o.what === "desktop") { w.showDesktop(); return good("") }
            if (o.what === "close-all") return !w.list.length ? good(qsTr("No windows are open")) : confirm(qsTr("Close all %1 windows?").arg(w.list.length), () => { for (const x of w.list.slice()) w.closeUuid(x.uuid) }, qsTr("Closing"))
            if (!open.length) return bad(qsTr("There's no window in front"))
            if (o.what === "close") { w.arrange("close"); return good(qsTr("Closed")) }
            w.arrange({maximize: "max", minimize: "minimize", left: "left", right: "right"}[o.what])
            return good("")
        },
        "app.open": (o, n) => {
            const f = n.apps.search(o.what)
            if (!f.length) return o.doubt ? Object.assign(bad(qsTr("I can't do that yet")), {nothing: true}) : bad(qsTr("Cannot find \"%1\"").arg(o.what))
            n.apps.launch(f[0])
            return good(qsTr("I'll open %1").arg(f[0].name), {gesture: "point"})
        },
        "app.close": (o, n) => {
            const q = n.apps.fold(o.what), w = n.windows.list.filter(x => n.apps.fold((n.apps.info(n.apps.key(x.app)).name || "") + " " + x.title).includes(q))
            if (!w.length) return bad(qsTr("“%1” isn't open").arg(o.what))
            for (const x of w) n.windows.closeUuid(x.uuid)
            return good(qsTr("Closing %1").arg(o.what))
        },
        "settings": (o, n) => { n.launch("settings", String(o.at).replace(/ /g, "")); return good(qsTr("Opening Settings"), {gesture: "point"}) },
        "panel": (o, n) => { n.show(o.what); return good("") },
        "folder": (o, n, s, cb) => { folder.what = o.what; folder.cb = cb; folder.running = true },
        "search": (o, n) => { if (!n.launcherOpen) n.toggleLauncher(); const q = o.what; Qt.callLater(() => { n.finder.text = q }); return good("") },
        "web": o => { Quickshell.execDetached(["xdg-open", "https://duckduckgo.com/?q=" + encodeURIComponent(o.what)]); return good(qsTr("Searching the web")) },
        "weather": (o, n) => {
            const s = n.sky
            if (!s.placed) { missing = {before: "vivo en ", after: ""}; return good(qsTr("What city are you in?"), {question: true}) }     // untranslated
            if (!s.present) return bad(s.error || qsTr("I don’t know the weather yet"))
            const t = s.now, d = t.days[1]
            if (o.morning) return good(d ? qsTr("Tomorrow, %1, between %2 and %3 degrees").arg(s.word(d.sky).toLowerCase()).arg(d.min).arg(d.max) + (d.rain >= 40 ? qsTr(". It may rain: %1%").arg(d.rain) : "") : qsTr("I don’t know that yet"))
            if (o.rain) return good(s.wet ? qsTr("It’s raining right now") : t.rain ? qsTr("Yes, around %1").arg(s.about(t.rain.hour)) : qsTr("It doesn’t look like rain in the next few hours"))
            return good(qsTr("%1 degrees in %2. %3").arg(t.degrees).arg(t.place.name).arg(s.word(t.sky, t.night)) + (Math.abs(t.sensation - t.degrees) >= 3 ? qsTr(", and it feels like %1").arg(t.sensation) : ""))
        },
        "weather.place": (o, n, s, cb) => { n.sky.settle(o.what, (ok, text) => cb(ok ? good(qsTr("Got it: %1. Now I can tell you the weather").arg(text)) : bad(text))) },

        // ── what Nako does besides replying. `actions`: buttons for anyone who can display them ──
        "memory.save": (o, n, s, cb) => memory.ask(["memories", "save", o.text], r => cb(r.ok ? good(r.known ? qsTr("I already knew that, but noted") : qsTr("I'll remember: %1").arg(r.memory.text), {gesture: "jot"}) : bad(r.error))),
        "memory.search": (o, n, s, cb) => memory.ask(["memories", "search", o.text], r => {
            if (!r.ok) return cb(bad(r.error))
            const l = r.found
            if (l.length) return cb(good(l.slice(0, 3).map(x => qsTr("You told me: %1").arg(x.text)).join("\n"), {gesture: "occur"}))
            if (o.doubt) { unknown(o.text); return cb(Object.assign(bad(qsTr("I can't do that yet")), {nothing: true})) }
            cb(good(qsTr("You haven't told me about that"), {actions: [{text: qsTr("Search my files"), run: () => { if (n.mascot.out) n.mascot.quietDown(); doing["search"]({what: o.text}, n) }}, {text: qsTr("Okay"), run: null}]}))
        }),
        "memory.show": (o, n, s, cb) => memory.ask(["memories", "list"], r => {
            const l = r.memories ?? []
            cb(l.length ? good(l.slice(0, 4).map(x => "• " + x.text).join("\n") + (l.length > 4 ? "\n" + qsTr("and %1 more").arg(l.length - 4) : ""), {actions: [{text: qsTr("See them all"), run: () => { n.mascot.quietDown(); n.launch("settings", "mascot") }}, {text: qsTr("Okay"), run: null}]}) : good(qsTr("Nothing yet. Try: “remember that the passport is in the blue drawer”")))
        }),
        "memory.remove": (o, n, s, cb) => memory.ask(["memories", "search", o.text], r => {
            const m = r.found?.[0]
            if (!m) return cb(good(qsTr("You haven't told me about that")))
            cb(confirmLater(qsTr("Shall I forget this? “%1”").arg(m.text), done => memory.ask(["memories", "remove", m.id], q => done(q.ok ? good(qsTr("Forgotten")) : bad(q.error)))))
        }),
        "focus": (o, n) => good(o.on ? n.mascot.focus.start(o.ms) : n.mascot.focus.stop()),
        "focus.pause": (o, n) => good(n.mascot.focus.rest(o.ms)),
        "focus.show": (o, n, s, cb) => { const f = n.mascot.focus; if (!f.on && !f.resting) return doing["time.show"]({what: "timerList"}, n); return good(f.say()) },
        "focus.today": (o, n) => good(n.mascot.focus.sum()),
        "summary": (o, n) => {
            const m = n.mascot, r = m.since_(m.awaySince || Date.now() - 3 * 3600000)
            return r ? good(r.text, {actions: r.buttons.map(b => ({text: b.text, run: () => r.then(b.id)}))}) : good(qsTr("Nothing new. All quiet here"))
        },
        "downloads": (o, n, s, cb) => { if (o.what === "undo") n.mascot.errands.untidy(cb); else n.mascot.errands.tidy(cb) },
        "bottle.write": (o, n) => { n.mascot.bottles.write(o.to, o.text); return good("") },
        "bottle.show": (o, n) => { n.mascot.bottles.open(); return good("") },
        "nook": (o, n) => { n.show("nook", o.tab); return good("") },
        "nako": o => good("", {nako: o.what, thing: o.thing})
    })

    Tool { id: memory; bin: root.nakar.bin }
    Timer { id: wakeNotices; onTriggered: root.nakar.notices.setQuiet(false) }
    Process {
        id: disk
        property var cb: null
        command: ["df", "-B1", "--output=avail,size", Quickshell.env("HOME")]
        stdout: StdioCollector {
            onStreamFinished: {
                const m = text.match(/(\d+)\s+(\d+)\s*$/)
                disk.cb(m ? root.good(qsTr("%1 free of %2 remaining").arg(Qt.locale().formattedDataSize(Number(m[1]), 0)).arg(Qt.locale().formattedDataSize(Number(m[2]), 0)), {sad: m[1] / m[2] < .08}) : root.bad(qsTr("I couldn't check the disk")))
            }
        }
    }
    // A home folder by name: opens whichever one exists
    Process {
        id: folder
        property string what: ""
        property var cb: null
        command: ["find", Quickshell.env("HOME"), "-maxdepth", "2", "-type", "d", "-iname", what.replace(/[*?\[\]\\]/g, "") + "*", "-not", "-path", "*/.*", "-print", "-quit"]
        stdout: StdioCollector {
            onStreamFinished: {
                const d = text.trim()
                if (d) Quickshell.execDetached(["xdg-open", d])
                folder.cb(d ? root.good(qsTr("I'll open %1").arg(d.split("/").pop()), {gesture: "point"}) : root.bad(qsTr("Cannot find \"%1\"").arg(folder.what)))
            }
        }
    }
    // Spoken notes are appended to what is already written in the Note widget
    FileView {
        id: noter
        property var cb: null
        function save(text, done) {
            let now = ""
            try { now = JSON.parse(noter.text() || "{}").text || "" } catch (e) {}
            cb = done
            setText(JSON.stringify({text: (now.trim() ? now.replace(/\s+$/, "") + "\n" : "") + text}) + "\n")
        }
        path: root.stateDir + "/notes.json"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onSaved: { if (cb) cb(true); cb = null }
        onSaveFailed: { if (cb) cb(false); cb = null }
    }
}
