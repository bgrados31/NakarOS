// Reports each window that goes away and whether its application quit or crashed. KWin reports the windows;
// `nakar watcher exits` finds out how the process ended.
import QtQuick
import Quickshell.Io

Process {
    id: root
    signal low(var occurrence)
    // KWin activates the next window before reporting that the previous one is gone. Focus waits a little so it is reported afterwards.
    property string focus: ""
    readonly property Timer later: Timer { interval: 120; onTriggered: root.tell("activewindowv2", root.focus) }
    // An application's dialogs do not arrive as windows, so none of these is one.
    function clients() { return ToplevelManager.toplevels.values.map(w => Object.assign({}, w.lastIpcObject, {floating: false, screen: w.screenName})) }
    function monitors() {
        return Hyprland.monitors.values.map(m => Object.assign({}, m.lastIpcObject, {focused: m.name === Hyprland.focusedMonitor?.name}))
    }
    function tell(name, data, more) { if (running) write(JSON.stringify(Object.assign({ev: name, data: data}, more)) + "\n") }
    command: Program.order("watcher", "exits")
    stdinEnabled: true
    onStarted: tell("start", "", {clients: clients()})
    stdout: SplitParser { onRead: line => { try { root.low(JSON.parse(line)) } catch (e) {} } }
    readonly property Connections events: Connections {
        target: Hyprland
        function onRawEvent(event) {
            if (event.name === "openwindow") root.tell(event.name, event.data, {clients: root.clients()})
            else if (event.name === "closewindow") root.tell(event.name, event.data, {monitors: root.monitors()})
            else if (event.name === "activewindowv2") { root.focus = event.data; root.later.restart() }
            else if (event.name === "windowtitlev2" || event.name === "movewindowv2") root.tell(event.name, event.data)
        }
    }
    readonly property Connections screens: Connections {
        target: ToplevelManager
        function onScreenMoved(w) { root.tell("screen", w.address + "," + w.screenName) }
    }
}
