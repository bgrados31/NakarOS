// A window that fills a screen, and its upper edge: with it the bar can seem part of it, instead of leaving a strip of wallpaper above.
// KWin gives a picture of the window only when it may have changed (it comes to the front, another title, light or dark): nothing is watched in between.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var screen
    readonly property var window: nakar.effort.filler(screen)
    readonly property string uuid: window?.uuid ?? ""
    readonly property string title: window?.title ?? ""
    readonly property bool night: nakar.mode.dark
    property var known: ({})             // edge of each window, to have it at once when coming back
    property var titled: ({})            // and whether the bar has to carry its title: {uuid: bool}
    readonly property var its: known[uuid] ?? null
    readonly property color letters: nakar.theme.colors.text
    // The letters of the theme, or the opposite ones when they would not be read on that window
    readonly property color ink: !its || its.light === letters.hslLightness > .5 ? letters : its.light ? "#ffffff" : "#0b1a20"
    readonly property var filling: uuid ? ({uuid: uuid, color: its?.color ?? nakar.theme.colors.surface, line: its?.line ?? "", ink: ink, titled: titled[uuid] === true || nakar.windows.carrying.includes(screen.name) && window.app.startsWith("org.nakar."), title: title, icon: window.icon, row: window.row, active: window.active}) : null

    onUuidChanged: { if (uuid) asks.go(); soon.restart(); later.restart() }
    onNightChanged: { soon.restart(); later.restart() }
    onTitleChanged: if (!calm.running) { soon.restart(); calm.restart() }
    Component.onCompleted: if (uuid) asks.go()
    Timer { id: soon; interval: 220; onTriggered: root.look() }
    Timer { id: later; interval: 1600; onTriggered: { root.look(); if (root.uuid) asks.go() } }          // some paint their colors or swap decoration after opening
    Timer { id: calm; interval: 5000 }                                       // there are titles that change every second
    function look() { if (!uuid || eye.running) return; eye.of = uuid; eye.command = [nakar.bin, "desktop", "edge", uuid]; eye.running = true }
    Process {
        id: eye
        property string of: ""
        stdout: StdioCollector { onStreamFinished: { try { const e = JSON.parse(text); if (JSON.stringify(root.known[eye.of]) !== JSON.stringify(e)) root.known = Object.assign({}, root.known, {[eye.of]: e}) } catch (x) {} } }
        onExited: if (of !== root.uuid) soon.restart()
    }
    // windows/order.cpp knows which ones bring their own bar
    Process {
        id: asks
        property string of: ""
        function go() { if (running) return; of = root.uuid; command = ["busctl", "--user", "--json=short", "call", "org.kde.KWin", "/org/nakar/Windows", "org.nakar.Windows", "titled", "s", of]; running = true } // untranslated
        stdout: StdioCollector { onStreamFinished: { try { root.titled = Object.assign({}, root.titled, {[asks.of]: JSON.parse(text).data[0]}) } catch (x) {} } }
        onExited: if (root.uuid && of !== root.uuid && root.titled[root.uuid] === undefined) go()
    }
}
