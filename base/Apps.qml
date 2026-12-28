// Apps: search, open, pin, and group them with their windows for the bar.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root
    property var windows: null
    property bool showRunning: true
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    // Pinned to the bar and launcher: list of identifiers in ~/.config/nakar/pinned.json
    property var pinnedIds: ["org.nakar.files", "brave-browser", "firefox", "org.nakar.store", "org.nakar.gallery", "org.nakar.music", "org.nakar.documents", "org.nakar.settings", "org.nakar.terminal"]
    readonly property var pinned: DesktopEntries.applications.values && pinnedIds.map(id => DesktopEntries.byId(id)).filter(a => a)
    // KDE tools that already have a replacement here: listing them would only confuse users. They remain installed
    readonly property var repeated: ["cups", "systemsettings", "kdesystemsettings", "org.kde.plasma.emojier", "org.kde.kmenuedit", "org.kde.drkonqi.coredump.gui", "org.kde.kinfocenter", "org.kde.kwalletmanager", "org.kde.konsole"]
    readonly property var all: Array.from(DesktopEntries.applications.values).filter(a => !repeated.includes(a.id)).sort((a, b) => a.name.localeCompare(b.name))
    // How often and when each one was used: {id: [count, last time]}
    property var usage: ({})
    readonly property var frequent: all.filter(a => usage[a.id]).sort((a, b) => weight(b.id) - weight(a.id))

    FileView {
        id: pins
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/pinned.json"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { const l = JSON.parse(text()); if (Array.isArray(l)) { root.pinnedIds = l.filter(x => typeof x === "string"); Qt.callLater(root.moves) } } catch (e) { console.warn("Pinned: file cannot be read") } }
    }
    // Our terminal takes the place Konsole had in the bar, once: whoever pins Konsole afterwards keeps it
    function moves() {
        if (!moved.known || moved.done || !DesktopEntries.byId("org.nakar.terminal")) return
        moved.done = true; moved.setText('{"terminal":true}')
        if (isPinned("org.kde.konsole")) keep(pinnedIds.filter(p => p !== "org.nakar.terminal").map(p => p === "org.kde.konsole" ? "org.nakar.terminal" : p))
    }
    FileView {
        id: moved
        property bool known: false
        property bool done: false
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/moved.json"
        printErrors: false
        onLoaded: { done = text().includes("terminal"); known = true }
        onLoadFailed: { known = true; Qt.callLater(root.moves) }
    }
    // Put away by the person, for a launcher that lets them: it keeps them out of its list, and shows them on request
    property var hidden: []
    function hide(id, on) { hidden = hidden.filter(h => h !== id).concat(on ? [id] : []); away.setText(JSON.stringify(hidden)) }
    FileView {
        id: away
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/hidden-apps.json"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { const l = JSON.parse(text()); if (Array.isArray(l)) root.hidden = l.filter(x => typeof x === "string") } catch (e) { console.warn("Hidden apps: file cannot be read") } }
    }
    FileView {
        id: uses
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/uses.json"
        printErrors: false
        onLoaded: { try { const u = JSON.parse(text()); if (u && typeof u === "object") root.usage = u } catch (e) { console.warn("Usage: file cannot be read") } }
    }

    // ── fijar ──
    function isPinned(id) { return pinnedIds.includes(id) }
    function keep(list) { pinnedIds = list; pins.setText(JSON.stringify(list)) }
    function pin(id) { if (!isPinned(id)) keep(pinnedIds.concat([id])) }
    function unpin(id) { keep(pinnedIds.filter(p => p !== id)) }
    // places it at index `to` among the visible ones (there may be pinned entries for uninstalled apps)
    function movePin(id, to) {
        const seen = pinned.map(a => a.id).filter(p => p !== id), before = seen[to], rest = pinnedIds.filter(p => p !== id)
        rest.splice(before === undefined ? rest.length : rest.indexOf(before), 0, id)
        keep(rest)
    }

    // ── buscar ──
    function fold(text) { return String(text).normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase() }
    function weight(id) {       // used often and recently weighs more
        const u = usage[id]
        return u ? Math.log2(u[0] + 1) * 6 + Math.max(0, 14 - (Date.now() - u[1]) / 86400000) : 0
    }
    readonly property var index: all.map(app => ({app: app, name: fold(app.name), words: fold(app.name).split(/[\s\-_.]+/),
        more: fold([app.genericName, app.keywords?.join(" "), app.id].join(" ")).split(/[\s\-_.;,]+/), about: fold(app.comment)}))
    function score(it, token) {
        if (it.name.startsWith(token)) return 120
        if (it.words.some(w => w.startsWith(token))) return 95
        if (it.more.some(w => w.startsWith(token))) return 55
        if (it.name.includes(token)) return 45
        return token.length > 2 && it.about.includes(token) ? 20 : 0
    }
    // letters in order even if some are missing: "frefox" also finds Firefox
    function loose(name, token) { let at = 0; for (const c of token) { at = name.indexOf(c, at) + 1; if (!at) return false } return true }
    function search(text) {
        const tokens = fold(text.trim()).split(/\s+/).filter(t => t)
        if (!tokens.length) return all
        let found = index.map(it => { const s = tokens.map(t => score(it, t)); return {app: it.app, s: s.includes(0) ? 0 : s.reduce((a, b) => a + b) / s.length + weight(it.app.id) + (it.name === tokens.join(" ") ? 60 : 0)} }).filter(f => f.s)
        if (!found.length && tokens.join("").length > 3) found = index.filter(it => loose(it.name, tokens.join(""))).map(it => ({app: it.app, s: weight(it.app.id)}))
        return found.sort((a, b) => b.s - a.s || a.app.name.localeCompare(b.app.name)).map(f => f.app)
    }
    // Through `nakar run`: programs do not inherit what is only for our windows
    // Games ask for the powerful card, when there are two; `strong` asks for it for anything else
    function execute(entry, strong) { Quickshell.execDetached({command: (entry.runInTerminal ? [bin, "terminal", "-e"] : [bin, "run"].concat(strong || entry.categories?.includes("Game") ? ["--strong"] : [])).concat(entry.command), workingDirectory: entry.workingDirectory}) }
    function launch(app, strong) {
        execute(app, strong)
        used(app.id)
        opens(app.id)
    }
    // The ones that were asked for and have not shown a window yet: {id: [when, windows it had]}. The bar says so, because some take seconds
    property var opening: ({})
    function opens(id) {
        const k = key(id), o = Object.assign({}, opening)
        o[k] = [Date.now(), (groups[k] ?? []).length]
        opening = o
    }
    function settles() {      // it has one more, it came to the front, or it was not going to: one that was open may only have listened
        const now = Date.now(), rest = {}
        for (const k in opening) {
            const [at, had] = opening[k], w = groups[k] ?? []
            if (w.length <= had && !(had && now - at > 150 && w.some(x => x.active)) && now - at < (had ? 2500 : 9000)) rest[k] = opening[k]
        }
        if (Object.keys(rest).length !== Object.keys(opening).length) opening = rest
    }
    onGroupsChanged: settles()
    Timer { running: Object.keys(root.opening).length > 0; interval: 500; repeat: true; onTriggered: root.settles() }
    function used(id) {        // for `frequent`, when it was opened in another way: one of its actions
        const u = Object.assign({}, usage); u[id] = [(u[id]?.[0] ?? 0) + 1, Date.now()]
        usage = u; uses.setText(JSON.stringify(u))
    }

    // Go to the window of an app that was used last; false if it has none
    function visit(id) {
        const w = groups[id] ?? []
        if (w.length) windows.activate((windows.mru.find(m => w.some(x => x.uuid === m.uuid)) ?? w[0]).row)
        return w.length > 0
    }

    // ── those that stay running without a window (`system.tray`): which app each one is, and going to it ──
    function resident(item) {
        const word = fold(item.title || item.tooltipTitle || "").trim(), id = fold(item.id).replace(/[_-]?(status[_-]?icon|tray)?([_-]?\d+)?$/, "")
        const is = a => [a.id, a.startupClass, a.name].some(n => { const f = fold(n ?? ""); return f !== "" && (f === word || f === id || f.split(".").pop() === id) })
        const app = all.find(a => groups[a.id] && is(a)) ?? all.find(is) ?? null
        return {app: app, name: app?.name || item.title || item.tooltipTitle || (id ? id[0].toUpperCase() + id.slice(1) : item.id)}
    }
    // Its window to the front. Without one it is told, and if it does nothing, it is opened again: that brings back most of them
    function approach(item) {
        const app = resident(item).app
        if (app && visit(app.id)) return
        if (!item.onlyMenu) item.activate()
        if (app) { calls.app = app; opens(app.id); calls.restart() }
    }
    Timer { id: calls; property var app: null; interval: 900; onTriggered: if (app && !(root.groups[root.key(app.id)] ?? []).length) root.execute(app) }

    // Close all the windows of an app; `force`, end it without asking (the engine of Activity, which refuses with what holds the session)
    function quit(id, force) {
        const w = groups[id] ?? []
        if (!force) { for (const x of w) windows.closeUuid(x.uuid); return }
        const pids = w.map(x => x.pid).filter((p, i, l) => p > 1 && l.indexOf(p) === i)
        if (pids.length) Quickshell.execDetached(["sh", "-c", 'printf "%s\\n" "$2" | exec "$1" activity', "sh", bin, JSON.stringify({do: "close", pids: pids, force: true})])      // untranslated
    }

    // The one the person uses for something ("browser", "terminal", "mail", "music"…), as chosen in Settings: cb(app), or null if there is none
    function usual(what, cb) { asked = asked.concat([{what: what, cb: cb}]); if (!chosen.running) chosen.running = true }
    property var asked: []
    Process {
        id: chosen
        command: [root.bin, "settings", "apps", "defaults"]
        stdinEnabled: true
        onStarted: stdinEnabled = false      // it waits for options until the input is closed
        stdout: StdioCollector { id: answer }
        onExited: {
            stdinEnabled = true
            let d = {}
            try { d = JSON.parse(answer.text).defaults ?? {} } catch (e) {}
            const l = root.asked; root.asked = []
            for (const a of l) a.cb(DesktopEntries.byId(String(d[a.what]?.current ?? "").replace(/\.desktop$/, "")))
        }
    }

    // ── the bar: pinned items in place, followed by other open apps ──
    function entry(id) { return DesktopEntries.byId(id) ?? DesktopEntries.heuristicLookup(id) }
    // Some apps bring a second, hidden entry for the same program (Brave does), and KWin may name either: the one people see counts
    function key(id) { const e = entry(id); return !e ? id : !e.noDisplay ? e.id : all.find(a => a.startupClass && a.startupClass === e.startupClass)?.id ?? e.id }
    readonly property var groups: {
        const g = {}
        for (const w of windows?.list ?? []) { const k = key(w.app); (g[k] = g[k] || []).push(w) }
        return g
    }
    readonly property var dock: {
        const p = pinned.map(a => a.id)
        return showRunning ? p.concat(Object.keys(groups).filter(k => !p.includes(k)), Object.keys(opening).filter(k => !p.includes(k) && !groups[k] && entry(k))) : p
    }
    // Reading the list again replaces an app that the person changed, and the one it had before is left with what the system says: `all`
    // makes whoever asks here look it up again
    function info(id) {
        const a = all && DesktopEntries.byId(id), w = groups[id] ?? []
        return {id: id, app: a, name: a?.name ?? w[0]?.title ?? id, icon: a?.icon || w[0]?.icon || "application-x-executable", pinned: isPinned(id), windows: w, active: w.some(x => x.active), waiting: w.some(x => x.waiting), opening: !!opening[id]}
    }
}
