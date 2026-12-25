// Launcher search: apps, calculations, files, computer commands, settings, and web, in one ranked list.
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Index

Scope {
    id: root
    required property var nakar
    property string text: ""
    readonly property string asked: text.trim()
    property var calc: null              // {text, detail, copy}
    property var files: []
    property var storeHit: null          // {title, detail, target}
    property var recent: []              // recently used files
    readonly property bool searching: asked !== "" && helper.running && !done
    property bool done: true
    property int seq: 0

    // Each result: {kind, section, title, detail, icon (from icon theme) or stroke (outline), …}
    readonly property var results: {
        if (!asked) return []
        const apps = nakar.apps.search(asked).slice(0, 6).map(a => ({kind: "app", section: qsTr("Applications"), title: a.name, detail: a.genericName || a.comment, icon: a.icon, app: a, id: a.id}))
        const orders = matching().slice(0, 4), out = []
        if (calc) out.push({kind: "calc", section: qsTr("Result"), title: calc.text, detail: calc.detail, stroke: "equal", copy: calc.copy})
        // exact name matches come first, whether app or command
        // Settings items already shown as computer commands are not repeated
        const pages = Search.quick(asked, {bluetooth: nakar.system.bluetooth.present, brightness: nakar.system.brightness.present}, 6)
            .filter(p => !orders.some(o => nakar.apps.fold(o.title) === nakar.apps.fold(p.title))).slice(0, 3)
            .map(p => ({kind: "setting", section: qsTr("Settings"), title: p.title, detail: p.desc, stroke: Pages.pageList().find(x => x.id === p.page)?.icon ?? "sliders", target: p.page + ":" + p.anchor}))
        const first = orders.length && orders[0].exact && !(apps.length && nakar.apps.fold(apps[0].title).startsWith(nakar.apps.fold(asked)))
        const starts = l => l.length > 0 && nakar.apps.fold(l[0].title).startsWith(nakar.apps.fold(asked))
        const named = [apps, orders, pages].filter(starts)
        out.push(...(first ? [...orders, ...apps, ...pages] : named.length === 1 && starts(pages) ? [...pages, ...apps, ...orders] : [...apps, ...orders, ...pages]))
        out.push(...files.slice(0, out.length ? 8 : 14).map(f => ({kind: "file", section: qsTr("Files", "items"), title: f.name, detail: where(f.dir), icon: f.kind === "dir" ? "folder" : "", fileKind: f.kind, path: f.path, size: f.size, mtime: f.mtime})))
        const isUrl = /^(https?:\/\/)?[\w-]+(\.[\w-]+)*\.[a-z]{2,}(\/\S*)?$/i.test(asked)
        if (!isUrl && storeHit) out.push({kind: "store", section: qsTr("Store"), title: storeHit.title, detail: storeHit.detail, stroke: "store", target: storeHit.target})
        out.push(isUrl ? {kind: "web", section: qsTr("Web"), title: qsTr("Open %1").arg(asked), detail: qsTr("In the browser"), stroke: "globe", url: /^https?:/i.test(asked) ? asked : "https://" + asked}
            : {kind: "web", section: qsTr("Web"), title: qsTr("Search \"%1\"").arg(asked), detail: qsTr("On the web, in the browser"), stroke: "globe", url: "https://duckduckgo.com/?q=" + encodeURIComponent(asked)})
        return out
    }
    readonly property string home: Quickshell.env("HOME")
    function where(dir) { return dir === home ? qsTr("Home folder") : String(dir).startsWith(home + "/") ? dir.slice(home.length + 1).split("/").join(" › ") : dir }

    // ── computer commands ──
    readonly property var orders: {
        const n = nakar, s = n.system, can = s.session.can, o = []
        const add = (title, stroke, words, run, detail) => o.push({kind: "order", section: qsTr("This computer"), title: title, stroke: stroke, words: words, run: run, detail: detail ?? ""})
        add(n.mode.dark ? qsTr("Light mode") : qsTr("Dark mode"), n.mode.dark ? "sun" : "moon", qsTr("light dark mode theme night day appearance"), () => n.mode.toggle(), qsTr("Switch appearance"))
        add(qsTr("Wallpaper"), "image", qsTr("wallpaper desktop background image"), () => n.show("background"), qsTr("Choose another"))
        if (s.network.hasWifi) add(qsTr("Wi-Fi"), "wifi", qsTr("wifi wi-fi network internet wireless"), () => n.show("control", "wifi"), s.network.connected ? s.network.name : qsTr("Not connected"))
        if (s.bluetooth.present) add(qsTr("Bluetooth"), "bluetooth", qsTr("bluetooth headphones controller"), () => n.show("control", "bluetooth"), s.bluetooth.on ? qsTr("On") : qsTr("Off"))
        if (s.sound.present) add(qsTr("Sound"), "speaker", qsTr("sound volume audio speakers microphone"), () => n.show("control", "sound"), qsTr("Outputs, microphone, and per-app volume"))
        if (s.brightness.present || s.night.present) add(qsTr("Display"), "sun", qsTr("display screen brightness light"), () => n.show("control", "screen"), qsTr("Brightness, night light, and appearance"))
        add(qsTr("Project"), "window", qsTr("project projector second screen duplicate extend monitor hdmi"), () => n.show("project"), qsTr("Duplicate or extend to another screen"))
        if (s.night.present) add(s.night.on ? qsTr("Turn off night light") : qsTr("Night light"), "lamp", qsTr("night light warm blue light"), () => s.night.toggle(), qsTr("Rest your eyes"))
        if (s.awake.present) add(s.awake.on ? qsTr("Allow sleep") : qsTr("Keep awake"), "coffee", qsTr("keep awake caffeine prevent sleep"), () => s.awake.toggle(), qsTr("Screen won't turn off"))
        add(n.notices.quiet ? qsTr("Resume notifications") : qsTr("Do not disturb"), n.notices.quiet ? "bell" : "belloff", qsTr("do not disturb mute notifications silent"), () => n.notices.setQuiet(!n.notices.quiet))
        add(qsTr("Take a screenshot"), "shot", qsTr("screenshot capture screen snip crop area"), () => n.show("capture"))
        if (s.clipboard.present) add(qsTr("Clipboard"), "paste", qsTr("clipboard copy paste history"), () => n.show("clipboard"), qsTr("What you copied recently"))
        add(qsTr("See all windows"), "grid", qsTr("windows all overview"), () => n.windows.overview())
        add(qsTr("Show desktop"), "window", qsTr("show desktop minimize all"), () => n.windows.showDesktop())
        if (can.lock !== false) add(qsTr("Lock"), "lock", qsTr("lock screen"), () => s.session.go("lock"))
        if (can.suspend !== false) add(qsTr("Sleep"), "sleep", qsTr("sleep suspend"), () => s.session.go("suspend"))
        if (can.hibernate) add(qsTr("Hibernate"), "sleep", qsTr("hibernate"), () => s.session.go("hibernate"))
        add(qsTr("Log out"), "exit", qsTr("log out sign out user"), () => n.show("session", "logout"))
        add(qsTr("Restart"), "refresh", qsTr("restart reboot"), () => n.show("session", "reboot"))
        add(qsTr("Shut down"), "power", qsTr("shut down power off turn off"), () => n.show("session", "shutdown"))
        return o
    }
    function matching() {
        const f = nakar.apps.fold, tokens = f(asked).split(/\s+/)
        if (asked.length < 2) return []
        return orders.filter(o => { const w = (f(o.title) + " " + o.words).split(/\s+/); return tokens.every(t => w.some(x => x.startsWith(t))) })
            .map(o => Object.assign({exact: f(o.title).startsWith(f(asked))}, o)).sort((a, b) => b.exact - a.exact)
    }

    // ── abrir ──
    function open(it) {
        if (!it) return
        nakar.launcherOpen = false
        if (it.kind === "app") nakar.apps.launch(it.app)
        else if (it.kind === "order") it.run()
        else if (it.kind === "calc") copy(it.copy)
        else if (it.kind === "setting") nakar.launch("settings", it.target)
        else if (it.kind === "store") Quickshell.execDetached([nakar.bin, "app", "store", it.target])
        else Quickshell.execDetached(["xdg-open", it.kind === "file" ? it.path : it.url])
    }
    function reveal(it) { nakar.launcherOpen = false; Quickshell.execDetached([nakar.bin, "show", it.path]) }
    function copy(what) { Quickshell.execDetached(["wl-copy", "--", what]) }

    // ── file search and calculator helper: lives while the launcher is open ──
    onAskedChanged: ask()
    function ask() {
        seq++
        if (!asked) { calc = null; files = []; storeHit = null; done = true; return }
        done = false; slow.restart()
        if (helper.running) helper.write(JSON.stringify({id: seq, q: asked}) + "\n")
    }
    Timer { id: slow; interval: 250; onTriggered: if (!root.done) { root.calc = null; root.files = []; root.storeHit = null } }     // previous results stay for a moment: no flicker
    Connections {
        target: root.nakar
        function onLauncherOpenChanged() { if (root.nakar.launcherOpen) { root.text = ""; lately.running = true } }
    }
    Process {
        id: helper
        running: root.nakar.launcherOpen
        command: [root.nakar.bin, "search"]
        stdinEnabled: true
        onStarted: if (root.asked) root.ask()
        onExited: root.done = true
        stdout: SplitParser {
            onRead: line => {
                let r; try { r = JSON.parse(line) } catch (e) { return }
                if (r.id !== root.seq) return
                slow.stop(); root.calc = r.calc ?? null; root.files = r.files ?? []; root.storeHit = r.store ?? null; root.done = r.done !== false
            }
        }
    }
    Process {
        id: lately
        command: [root.nakar.bin, "recent", "list", "8"]
        stdout: StdioCollector { onStreamFinished: { try { const r = JSON.parse(text); root.recent = r.items ?? r } catch (e) { root.recent = [] } } }
    }
}
