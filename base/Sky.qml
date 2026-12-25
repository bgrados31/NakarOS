// Current weather. Fetched by `nakar sky`, and only if the user has picked a city: without one, nothing is queried.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property string bin
    property bool online: true
    property var now: ({})                   // {degrees, sensation, sky, night, wind, humidity, rain, hours, days, place, when, old}
    readonly property bool present: now.degrees !== undefined
    property bool placed: false              // a city is selected
    property string error: ""
    readonly property bool wet: present && ["rain", "storm"].includes(now.sky)
    readonly property real celsius: !present ? 20 : now.place.unit === "f" ? (now.sensation - 32) / 1.8 : now.sensation

    function icon(sky, night) {
        return ({clear: night ? "moon" : "sun", lights: night ? "cloudMoon" : "cloudSun", clouds: "cloud", fog: "mist", rain: "rain", snow: "snow", storm: "storm"})[sky] ?? "cloud"
    }
    function word(sky, night) {
        return ({clear: night ? qsTr("Clear night") : qsTr("Clear sky"), lights: qsTr("Partly cloudy"), clouds: qsTr("Cloudy"), fog: qsTr("Fog"),
                 rain: qsTr("Rain"), snow: qsTr("Snow"), storm: qsTr("Thunderstorm")})[sky] ?? ""
    }
    function hour(h) { const d = new Date(2000, 0, 1, h); return Qt.formatTime(d, Qt.locale().timeFormat(Locale.ShortFormat)) }
    // "around 5", or "around 1"
    function about(h) { return (h % 12 === 1 ? qsTr("%1", "singular") : qsTr("%1")).arg(hour(h)) }
    function reload() { config.reload() }

    // ── pick the city ──
    function find(text, cb) { search.cb = cb; search.exec([bin, "sky", "search", text]) }
    function choose(place) { Quickshell.execDetached([bin, "sky", "place", JSON.stringify(place)]) }
    function forget() { Quickshell.execDetached([bin, "sky", "remove"]) }
    function settle(text, cb) { live.cb = cb; live.exec([bin, "sky", "live", text]) }
    Process {
        id: search
        property var cb: null
        stdout: StdioCollector { id: found }
        stderr: StdioCollector { id: lost }
        onExited: code => { let l = []; try { l = JSON.parse(found.text).places } catch (e) {} if (cb) cb(l, code ? lost.text.trim() : "") }
    }
    Process {
        id: live
        property var cb: null
        stdout: StdioCollector { id: lived }
        stderr: StdioCollector { id: unlived }
        onExited: code => { let p = null; try { p = JSON.parse(lived.text).place } catch (e) {} if (cb) cb(!!p, p ? p.name + (p.zone ? ", " + p.zone.split(", ").pop() : "") : unlived.text.trim()); cb = null }
    }

    FileView {
        id: config
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/sky.json"
        printErrors: false
        onLoaded: { root.placed = true; root.look() }
        onLoadFailed: { root.placed = false; root.now = {}; root.error = "" }
    }
    readonly property bool busy: ask.running
    function look() { if (placed) ask.exec([bin, "sky", "now"]) }
    function refresh() { if (placed && !busy) ask.exec([bin, "sky", "now", "--fresh"]) }      // asked for by the person: even if it was just looked at
    onOnlineChanged: if (online) soon.restart()
    Timer { id: soon; interval: 5000; onTriggered: root.look() }
    // Half an hour; if it failed, a little sooner
    Timer { interval: root.error || root.now.old ? 5 * 60000 : 30 * 60000; running: root.placed && root.online; repeat: true; onTriggered: root.look() }
    Process {
        id: ask
        stdout: StdioCollector { id: said }
        stderr: StdioCollector { id: failed }
        onExited: code => {
            if (code) { root.error = failed.text.trim(); return }
            root.error = ""
            try { const v = JSON.parse(said.text); root.now = v.degrees === undefined ? {} : v } catch (e) {}
        }
    }
}
