//@ pragma AppId org.nakar.terminal
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre
import "Paper.js" as Paper

// Terminal (`nakar terminal [FOLDER] [-- LINE]`): tabs, each with one or more panes, and what happens in them. The engine is the one of Konsole
// (nix/terminal.nix); bash gets its prompt and its suggestions from shell/start.bash, and tells when a command begins and ends.
AppWindow {
    id: win
    readonly property string word: qsTr("Terminal")
    title: here && here.label !== word ? here.label + " — " + word : word
    implicitWidth: 1000; implicitHeight: 660
    minimumSize: Qt.size(300, 200)

    // ── tabs and panes ──
    // A pane says which tab it belongs to: that way it stays alive whatever moves around it
    ListModel { id: tabs }                 // {key}
    ListModel { id: panes }                // {key, tab, folder_, order}
    readonly property alias tabs: tabs
    readonly property alias panes: panes
    property int made: 0
    property int tab: -1                   // key of the one that is seen
    property int pane: -1                  // key of the one that has the keyboard
    property var last: ({})                // {tab: pane}, to come back to where one was
    property var live: ({})                // {pane: Pane}
    // How each tab is divided: a pane, or {up, list, parts}, several side by side (or one above another) and how much each one takes
    property var trees: ({})
    readonly property var here: live[pane] ?? null
    readonly property int index: { let r = 0; for (let i = 0; i < tabs.count; i++) if (tabs.get(i).key === tab) r = i; return r }

    function keys(node) { return node === undefined ? [] : typeof node === "number" ? [node] : node.list.flatMap ? node.list.flatMap(n => keys(n)) : node.list.reduce((l, n) => l.concat(keys(n)), []) }
    function of(key) { return keys(trees[key]) }
    readonly property var seen: keys(trees[tab])
    // Where each pane is, from 0 to 1, and the lines between them: {path, i, up, at, from, to, x, y, width, height}
    readonly property var plan: {
        const o = {panes: {}, lines: []}
        const go = (n, x, y, w, h, path) => {
            if (n === undefined) return
            if (typeof n === "number") { o.panes[n] = [x, y, w, h]; return }
            const all = n.parts.reduce((a, b) => a + b, 0)
            let at = 0
            n.list.forEach((k, i) => {
                const s = n.parts[i] / all
                go(k, n.up ? x : x + at * w, n.up ? y + at * h : y, n.up ? w : s * w, n.up ? s * h : h, path.concat([i]))
                if (i) o.lines.push({path: path, i: i, up: n.up, x: n.up ? x : x + at * w, y: n.up ? y + at * h : y, long: n.up ? w : h, from: (n.up ? y : x) + (at - n.parts[i - 1] / all) * (n.up ? h : w), to: (n.up ? y : x) + (at + s) * (n.up ? h : w)})
                at += s
            })
        }
        go(trees[tab], 0, 0, 1, 1, [])
        return o
    }
    function shape(t, node) { const o = Object.assign({}, trees); if (node === undefined) delete o[t]; else o[t] = node; trees = o }
    function open(folder, order) {
        const t = ++made, p = ++made
        shape(t, p)
        tabs.append({key: t})
        panes.append({key: p, tab: t, folder_: folder || homeDir, order: order ? JSON.stringify(order) : ""})
        go(t, p)
    }
    function split(up) {
        up = !!up
        if (seen.length > 5) return say(qsTr("There is no room for more"), true)
        const p = ++made, was = pane
        const add = n => {
            if (n === was) return {up: up, list: [was, p], parts: [1, 1]}
            if (typeof n === "number") return n
            const i = n.list.indexOf(was)
            if (i < 0 || n.up !== up) return {up: n.up, list: n.list.map(add), parts: n.parts}
            const half = n.parts[i] / 2                    // half of what it had, and the others stay as they were
            return {up: up, list: n.list.slice(0, i + 1).concat([p], n.list.slice(i + 1)), parts: n.parts.slice(0, i).concat([half, half], n.parts.slice(i + 1))}
        }
        shape(tab, add(trees[tab]))
        panes.append({key: p, tab: tab, folder_: here?.folder || homeDir, order: ""})
        go(tab, p)
    }
    function go(t, p) { tab = t; pane = p ?? last[t] ?? of(t)[0]; last[t] = pane; Qt.callLater(focuses) }
    function focuses() { if (!face.choosing && !ask.shown) here?.take() }
    function goTo(i) { if (tabs.count) go(tabs.get((i + tabs.count) % tabs.count).key) }
    function beside(d) { const l = seen; go(tab, l[(l.indexOf(pane) + d + l.length) % l.length]) }
    function resize(line, part) {          // the line between two panes, taken to `part` of both
        const set = (n, path) => {
            if (path.length) return {up: n.up, list: n.list.map((k, i) => i === path[0] ? set(k, path.slice(1)) : k), parts: n.parts}
            const both = n.parts[line.i - 1] + n.parts[line.i]
            return {up: n.up, list: n.list, parts: n.parts.map((v, i) => i === line.i - 1 ? both * part : i === line.i ? both * (1 - part) : v)}
        }
        shape(tab, set(trees[tab], line.path))
    }
    // Without asking: its program ended, or the person already said yes
    function drop(key) {
        let t = -1
        for (let i = 0; i < panes.count; i++) if (panes.get(i).key === key) { t = panes.get(i).tab; panes.remove(i); break }
        if (t < 0) return
        const l = Object.assign({}, live); delete l[key]; live = l
        const before = of(t).indexOf(key)
        const cut = n => {
            if (n === key) return undefined
            if (typeof n === "number") return n
            const list = [], parts = []
            n.list.forEach((k, i) => { const c = cut(k); if (c !== undefined) { list.push(c); parts.push(n.parts[i]) } })
            return list.length > 1 ? {up: n.up, list: list, parts: parts} : list[0]
        }
        shape(t, cut(trees[t]))
        const rest = of(t)
        if (rest.length) { if (t === tab && pane === key) go(t, rest[Math.max(0, before - 1)]); else if (last[t] === key) last[t] = rest[0]; return }
        if (tabs.count === 1) { done = true; return quit() }
        const was = index
        for (let i = 0; i < tabs.count; i++) if (tabs.get(i).key === t) { tabs.remove(i); break }
        if (t === tab) goTo(Math.min(was, tabs.count - 1))
    }
    property bool done: false
    function busy(keys) { return keys.map(k => live[k]).filter(p => p && p.running) }
    function warn(list, then) {
        if (!list.length) return then()
        ask.confirm(list.length === 1 ? qsTr("Something is still running") : qsTr("%1 things are still running").arg(list.length),
                    qsTr("“%1” would stop halfway.").arg(list.map(p => p.command).join("”, “")), then, qsTr("Close anyway"))
    }
    function shut(key) { warn(busy([key]), () => drop(key)) }
    function shutTab(i) { const t = tabs.get(i).key; warn(busy(of(t)), () => of(t).forEach(k => drop(k))) }
    mayClose: () => {
        const l = done ? [] : busy(Object.keys(live))
        if (l.length) warn(l, () => { done = true; quit() })
        return !l.length
    }

    // ── what each one tells ──
    readonly property var tabItems: {
        const l = []
        for (let i = 0; i < tabs.count; i++) {
            const k = tabs.get(i).key
            const p = live[last[k]] ?? live[of(k)[0]], some = of(k).map(x => live[x]).filter(x => x)
            const news = some.find(x => x.news !== "")?.news ?? ""
            l.push({label: p?.label ?? word, icon: some.some(x => x.running) ? "play" : "terminal", dot: news === "bad" ? Theme.danger : news === "good" ? Theme.teal : ""})
        }
        return l
    }
    // Something long ended and nobody was looking
    function ended(p, code, lasted) {
        const looking = p.key === pane && active
        if (!looking) p.news = code ? "bad" : "good"
        if (lasted < 10000 || active) return
        Quickshell.execDetached([bin, "desktop", "notice", "org.nakar.terminal", code ? qsTr("It ended with an error") : qsTr("It finished"), p.last])
    }
    readonly property bool active: face.Window.active
    onActiveChanged: if (active && here) here.news = ""
    onPaneChanged: if (active && here) here.news = ""

    // ── how it looks ──
    readonly property alias prefs: prefs
    readonly property var its: Theme.data.terminal && Theme.data.terminal.colors?.length === 16 ? Theme.data.terminal : null
    readonly property bool night: prefs.paper === "dark" || (prefs.paper === "auto" && Theme.dark)
    readonly property var paper: prefs.paper !== "light" && its ? its : night ? Paper.dark : Paper.light
    readonly property var inks: [paper.background, paper.text].concat(Array.from(paper.colors))
    readonly property color ground: paper.background
    readonly property string picture: paper === its && its.image ? Format.url((its.image.startsWith("/") ? "" : (Theme.override || Theme.folder) + "/") + its.image) : ""
    readonly property string letters: Qt.fontFamilies().includes("JetBrains Mono") ? "JetBrains Mono" : "monospace" // untranslated
    function zoom(d) { prefs.size = d ? Math.max(8, Math.min(28, prefs.size + d)) : 12 }

    // ── the shell ──
    readonly property string shell: Quickshell.env("SHELL") || "bash"
    readonly property string rc: decodeURIComponent(Qt.resolvedUrl("shell/start.bash").toString().replace("file://", ""))
    // What is only for this window does not go into it
    readonly property var clean: ["env"].concat(["KB_LAYOUT_DIR", "COLORSCHEMES_DIR", "NAKAR_FILE", "NAKAR_WITH", "NAKAR_ORDER", "QT_IMAGEIO_MAXALLOC", "BLE_VERSION", "NAKAR_LEAN"].concat((Quickshell.env("NAKAR_LEAN") || "").split(",").filter(v => v)).map(v => "--unset=" + v))
    readonly property var bash: shell.split("/").pop() === "bash" ? [shell, "--rcfile", rc] : [shell]
    // `order`: {line}, written in the shell and that stays there, or {run: […]}, a program and nothing else
    function program(order) {
        if (order.run) return clean.concat(order.run)
        if (order.line) return clean.concat(["bash", "-c", 'eval "$1"; shift; exec "$@"', "bash", order.line], bash)
        return clean.concat(bash)
    }

    function say(t, bad) { toast.show(t, bad) }
    function follow(link) {
        Quickshell.execDetached(link.kind === "folder" ? [bin, "app", "files", link.text] : [bin, "run", "xdg-open", link.text])
    }
    function another() { Quickshell.execDetached([bin, "terminal", here?.folder || homeDir]) }

    FileView {
        path: win.stateDir + "/nakar/terminal.json"
        blockLoading: true; atomicWrites: true; printErrors: false; watchChanges: true
        onFileChanged: reload()
        onAdapterUpdated: writeAdapter()
        JsonAdapter { id: prefs; property int size: 12; property string paper: "dark"; property string cursor: "line"; property bool hello: true; property bool help: true; property bool drawing: true }
    }
    Component.onCompleted: {
        let order = null
        try { order = JSON.parse(Quickshell.env("NAKAR_ORDER") || "null") } catch (e) {}
        open(Quickshell.env("NAKAR_FILE"), order)
    }

    IpcHandler {
        target: "terminal"
        id: ipcTerminal
        function status(): string {
            const p = win.here
            return JSON.stringify({tabs: tabs.count, tab: win.index, panes: win.seen.length, at: win.seen.indexOf(win.pane), label: p?.label, folder: p?.folder, running: p?.running, command: p?.command, code: p?.code, size: [p?.columns, p?.lines], letter: prefs.size, marked: p?.marked,
                paper: prefs.paper, searching: face.searching, asking: ask.shown})
        }
        function text(): string { return win.here?.text() ?? "" }
        function write(t: string): void { win.here?.send(t) }
    }

    Shortcut { sequence: "Ctrl+Shift+T"; onActivated: win.open(win.here?.folder) }
    Shortcut { sequence: "Ctrl+Shift+N"; onActivated: win.another() }
    Shortcut { sequence: "Ctrl+Shift+W"; onActivated: win.shut(win.pane) }
    Shortcut { sequence: "Ctrl+Shift+Q"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+Shift+D"; onActivated: win.split(false) }
    Shortcut { sequence: "Ctrl+Shift+E"; onActivated: win.split(true) }
    Shortcut { sequences: ["Ctrl+Tab", "Ctrl+PgDown"]; enabled: tabs.count > 1; onActivated: win.goTo(win.index + 1) }
    Shortcut { sequences: ["Ctrl+Shift+Tab", "Ctrl+PgUp"]; enabled: tabs.count > 1; onActivated: win.goTo(win.index - 1) }
    Shortcut { sequences: ["Ctrl+Shift+Right", "Ctrl+Shift+Down"]; enabled: win.seen.length > 1; onActivated: win.beside(1) }
    Shortcut { sequences: ["Ctrl+Shift+Left", "Ctrl+Shift+Up"]; enabled: win.seen.length > 1; onActivated: win.beside(-1) }
    Repeater { model: tabs.count > 1 ? Math.min(9, tabs.count) : 0; Item { id: digit; required property int index; Shortcut { sequence: "Alt+" + (digit.index + 1); onActivated: win.goTo(digit.index) } } }
    Shortcut { sequences: ["Ctrl++", "Ctrl+=", "Ctrl+Shift+="]; onActivated: win.zoom(1) }
    Shortcut { sequence: "Ctrl+-"; onActivated: win.zoom(-1) }
    Shortcut { sequence: "Ctrl+0"; onActivated: win.zoom(0) }
    Shortcut { sequence: "Ctrl+Shift+F"; onActivated: face.search() }
    Shortcut { sequence: "Ctrl+Shift+A"; onActivated: win.here?.act("all") }
    Shortcut { sequence: "Ctrl+Shift+K"; onActivated: win.here?.act("clear") }
    // As everywhere else: copy if something is marked, and paste when nothing is running. A program that is running gets its own keys
    Shortcut { sequence: "Ctrl+Shift+C"; onActivated: win.here?.act("copy") }
    Shortcut { sequence: "Ctrl+C"; enabled: win.here?.marked ?? false; onActivated: win.here.act("copy") }
    Shortcut { sequences: ["Ctrl+Shift+V", "Shift+Insert"]; onActivated: win.here?.act("paste") }
    Shortcut { sequence: "Ctrl+V"; enabled: !(win.here?.running ?? true); onActivated: win.here.act("paste") }
    Shortcut { sequence: "F11"; onActivated: win.fullscreen = !win.fullscreen }

    Nacre.Face { id: face; app: win; anchors.fill: parent }
    Ask { id: ask; onClosed: win.here?.take() }
    Toast { id: toast; anchors.horizontalCenter: parent.horizontalCenter; y: parent.height - height - 22 }
}
