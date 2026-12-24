pragma Singleton
// The part of Quickshell.Hyprland that older themes use, served by KWin.
import QtQuick
import Quickshell

Singleton {
    id: root
    signal rawEvent(var event)
    readonly property string requestSocketPath: ""
    readonly property var toplevels: ToplevelManager.toplevels
    readonly property QtObject workspaces: QtObject {
        readonly property var values: ToplevelManager.desktopIds.map((_, i) => root.workspace(i + 1))
    }
    readonly property QtObject monitors: QtObject {
        readonly property var values: Quickshell.screens.map(s => root.monitorFor(s))
    }
    readonly property var focusedWorkspace: workspace(ToplevelManager.desktop)
    readonly property var focusedMonitor: monitorFor(ToplevelManager.activeToplevel?.screens[0] ?? Quickshell.screens[0])

    function workspace(number) {
        const windows = ToplevelManager.toplevels.values.filter(w => w.desktop === number && !w.minimized)
        return {id: number, name: String(number), active: number === ToplevelManager.desktop, focused: number === ToplevelManager.desktop,
                hasFullscreen: windows.some(w => w.fullscreen), toplevels: {values: windows}, lastIpcObject: {id: number, windows: windows.length}}
    }
    function monitorFor(screen) {
        if (!screen) return null
        const here = workspace(ToplevelManager.desktop)
        const ipc = {id: Quickshell.screens.indexOf(screen), name: screen.name, x: screen.x, y: screen.y, scale: screen.devicePixelRatio,
                     width: screen.width * screen.devicePixelRatio, height: screen.height * screen.devicePixelRatio,
                     activeWorkspace: {id: here.id, name: here.name}, specialWorkspace: {id: 0, name: ""}, reserved: [0, 0, 0, 0]}
        return Object.assign({}, ipc, {activeWorkspace: here, lastIpcObject: ipc})
    }
    function refreshToplevels() {}
    function refreshMonitors() {}
    function refreshWorkspaces() {}
    function dispatch(order) { run(order) }

    // The few Hyprland commands with an equivalent. The rest are logged so they do not fail silently.
    function run(order) {
        const address = /address:(0x[0-9a-f]+)/i.exec(order)?.[1]
        const space = /workspace\s*[=\s]\s*"?(\d+)/.exec(order)?.[1]
        const target = address ? ToplevelManager.byAddress(address) : ToplevelManager.activeToplevel
        if (/window\.close|closewindow/.test(order)) target?.close()
        else if (/window\.move|movetoworkspace/.test(order) && space) target?.toDesktop(Number(space))
        else if (/focus/.test(order) && address) target?.activate()
        else if (/focus|workspace/.test(order) && space) ToplevelManager.goTo(Number(space))
        else console.warn("Nakar.Compat: command without an equivalent:", order)
    }
    function tell(name, data) {
        rawEvent({name: name, data: data, parse: n => data.split(",").slice(0, n - 1).concat(data.split(",").slice(n - 1).join(","))})
    }
    Connections {
        target: ToplevelManager
        function onOpened(w) { root.tell("openwindow", [w.address, w.desktop, w.appId, w.title].join(",")) }
        function onRenamed(w) { root.tell("windowtitlev2", w.address + "," + w.title) }
        function onMoved(w) { root.tell("movewindowv2", w.address + "," + w.place) }
        function onClosed(w) { root.tell("closewindow", w.address) }
        function onActiveToplevelChanged() { root.tell("activewindowv2", ToplevelManager.activeToplevel?.address ?? "") }
        function onDesktopChanged() { root.tell("workspacev2", ToplevelManager.desktop + "," + ToplevelManager.desktop) }
    }
}
