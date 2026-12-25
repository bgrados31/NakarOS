// The windows that close, for a theme that wants to tell it: which one, on what screen, whether it could be seen, and whether its program fell.
// How a program ended comes from the kernel (`nakar watcher exits`), so it only works while somebody watches; nothing polls.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var windows
    required property var desktops
    // {app, title, screen, hidden, crashed, ahead}: `ahead` are the apps of the windows used after it, the last one first
    signal closed(var window)
    property var watchers: []
    function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }

    // The engine knows two places: 1, in view, and 2, out of it (minimized, or on another desktop)
    property var known: ({})
    property string front: ""
    function place(w) { return !w.minimized && (w.allDesktops || !w.desktops.length || w.desktops.includes(desktops.current)) ? 1 : 2 }
    function screenOf(w) { const g = w.screenGeometry; return Quickshell.screens.find(s => g && s.x === g.x && s.y === g.y)?.name ?? "" }
    function tell(ev, data, more) { engine.write(JSON.stringify(Object.assign({ev: ev, data: data}, more ?? {})) + "\n") }
    function look() {
        if (!engine.running) return
        const now = {}, fresh = []
        for (const w of windows.list) {
            if (!w.uuid) continue
            const n = now[w.uuid] = {place: place(w), screen: screenOf(w), title: w.title}, was = known[w.uuid]
            if (!was) { fresh.push({address: w.uuid, pid: w.pid, class: w.app, title: w.title, screen: n.screen, workspace: {id: n.place, name: ""}, focusHistoryID: windows.mruOrder.indexOf(w.uuid)}); continue }
            if (was.place !== n.place) tell("movewindowv2", w.uuid + "," + n.place + ",")
            if (was.screen !== n.screen) tell("screen", w.uuid + "," + n.screen)
            if (was.title !== n.title) tell("windowtitlev2", w.uuid + "," + n.title)
        }
        for (const id in known) if (!now[id]) tell("closewindow", id, {monitors: [{name: Quickshell.screens[0]?.name ?? "", activeWorkspace: {id: 1}, focused: true}]})
        if (fresh.length) tell("openwindow", "", {clients: fresh})
        known = now
        if (front !== windows.activeUuid) steady.start()
    }
    // When a window closes, the next one takes the keyboard first: it only counts as used once it keeps it
    Timer { id: steady; interval: 250; onTriggered: { root.front = root.windows.activeUuid; if (root.front && engine.running) root.tell("activewindowv2", root.front) } }
    Connections { target: root.windows; function onListChanged() { root.look() } }
    Connections { target: root.desktops; function onCurrentChanged() { root.look() } }
    Process {
        id: engine
        running: root.watchers.length > 0
        command: [root.windows.bin, "watcher", "exits"]
        stdinEnabled: true
        onStarted: { root.known = ({}); root.front = ""; root.look() }
        stdout: SplitParser {
            onRead: line => {
                let e
                try { e = JSON.parse(line) } catch (x) { return }
                root.closed({app: e.cls, title: e.title, screen: e.mon, hidden: e.unseen, crashed: e.t === "crash", ahead: e.ahead.map(w => w.cls)})
            }
        }
    }
}
