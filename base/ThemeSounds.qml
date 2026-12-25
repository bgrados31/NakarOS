// The sounds a theme brings (`sounds` in theme.json): its own, and the ones it changes of ours. The person decides whether the ones of the interface play, and how loud.
import QtQuick
import Quickshell
import Quickshell.Io

QtObject {
    id: root
    required property var theme
    readonly property bool present: Object.keys(theme.sounds).length > 0
    readonly property bool on: kept.on !== false
    readonly property real volume: Math.max(0, Math.min(1, kept.volume ?? theme.soundVolume))
    property var kept: ({})
    property var recent: []             // the latest ones, for the tests
    property var times: ({})
    // `gap`: something that repeats while it moves, such as a level, ticks at most once every so many milliseconds
    function play(name, gap) {
        if (!on || !theme.sounds[name]) return
        const now = Date.now()
        if (gap > 0 && now - (times[name] ?? 0) < gap) return
        times[name] = now; recent = recent.concat(name).slice(-6)
        Sound.play(name)
    }
    function setOn(yes) { put({on: yes === true}) }
    function setVolume(v) { put({volume: Math.max(0, Math.min(1, v))}) }
    function put(change) { kept = Object.assign({}, kept, change); file.setText(JSON.stringify(kept) + "\n") }
    readonly property Binding given: Binding { target: Sound; property: "given"; value: root.theme.sounds }
    readonly property Binding loud: Binding { target: Sound; property: "givenLevel"; value: root.volume }
    readonly property FileView file: FileView {
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/theme-sounds.json"
        blockLoading: true; printErrors: false; atomicWrites: true
        onLoaded: try { const o = JSON.parse(text()); if (o && typeof o === "object" && !Array.isArray(o)) root.kept = o } catch (e) { }
    }
}
