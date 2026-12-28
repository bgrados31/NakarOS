// A window that fills a screen, and the color of its upper edge: with it the bar can seem part of it, instead of leaving a strip of wallpaper above.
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
    property var known: ({})             // color of each window, to have it at once when coming back
    // Its own only if the letters of the bar can be read on it; otherwise, the one of the theme
    readonly property color ground: { const k = known[uuid], c = nakar.theme.colors.surface; if (!k) return c; const l = Qt.color(k).hslLightness; return night ? (l < .32 ? k : c) : l > .68 ? k : c }
    readonly property var filling: uuid ? ({uuid: uuid, color: ground}) : null

    onUuidChanged: { soon.restart(); later.restart() }
    onNightChanged: { soon.restart(); later.restart() }
    onTitleChanged: if (!calm.running) { soon.restart(); calm.restart() }
    Timer { id: soon; interval: 220; onTriggered: root.look() }
    Timer { id: later; interval: 1600; onTriggered: root.look() }          // some paint their colors after opening
    Timer { id: calm; interval: 5000 }                                       // there are titles that change every second
    function look() { if (!uuid || eye.running) return; eye.of = uuid; eye.command = [nakar.bin, "desktop", "edge", uuid]; eye.running = true }
    Process {
        id: eye
        property string of: ""
        stdout: StdioCollector { onStreamFinished: { const c = text.trim(); if (/^#[0-9a-f]{6}$/.test(c) && root.known[eye.of] !== c) root.known = Object.assign({}, root.known, {[eye.of]: c}) } }
        onExited: if (of !== root.uuid) soon.restart()
    }
}
