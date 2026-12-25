// The real base/System.qml, with nobody behind it, says once in a while who is talking.
import QtQuick
import Quickshell
import Quickshell.Io

ShellRoot {
    System { id: system; service: QtObject { property var state: ({}); property bool networking; property bool measuring; property bool locking; property bool warning; function call() {} } }
    IpcHandler {
        target: "voices"
        function watch(on: bool): void { system.sound.voices.watch("test", on) }
        function mute(): void { system.sound.toggleMic() }
        function status(): string { const v = system.sound.voices; return JSON.stringify({apps: system.sound.micApps, mine: v.mine, others: system.sound.streams.filter(s => v.others.includes(s.id)).map(s => s.name)}) }
    }
}
