pragma Singleton
// How the person wants the time written and which day the week starts on: what they chose in Settings › Date & time or,
// if they chose nothing, what their language does. `time` is for texts ("3:16 p. m.", "15:16"); `bare`, for big clocks ("3:16").
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root
    property var chosen: ({})
    readonly property string usual: Qt.locale().timeFormat(Locale.ShortFormat).replace(/[:.]ss|\s*t+$/g, "")
    readonly property bool twelve: chosen.use24h ? chosen.use24h === "false" : /a/i.test(usual)
    readonly property string format: twelve === /a/i.test(usual) ? usual : twelve ? (Qt.locale().name.startsWith("en") ? "h:mm AP" : "h:mm ap") : "H:mm"    // untranslated
    readonly property int firstDay: chosen.firstDayOfWeek ? Number(chosen.firstDayOfWeek) % 7 : Qt.locale().firstDayOfWeek      // 0 is Sunday
    function time(date) { return Qt.locale().toString(date, format) }
    function bare(date) { const h = date.getHours(); return (twelve ? h % 12 || 12 : h) + ":" + String(date.getMinutes()).padStart(2, "0") }
    function read(text) {
        const found = {}; let inside = false
        for (const line of String(text || "").split("\n")) {
            if (line.startsWith("[")) inside = line.trim() === "[Formats]"
            else if (inside && line.includes("=")) found[line.slice(0, line.indexOf("=")).trim()] = line.slice(line.indexOf("=") + 1).trim()
        }
        chosen = found
    }
    FileView {
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/plasma-localerc"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: root.read(text())
        onLoadFailed: root.read("")
    }
}
