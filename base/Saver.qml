// What a theme draws while nobody is at the computer (`saver` in theme.json). It locks nothing and turns nothing off: whoever keeps the screen on is the
// person, with «stay awake», and without it the computer goes on with its own times. It is not shown over a video, a game, a recording or a moment.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Mpris

Scope {
    id: root
    required property var nakar
    readonly property var theme: nakar.theme
    readonly property bool present: typeof theme.raw.saver === "string" && theme.raw.saver !== broken
    readonly property url view: present ? "file://" + theme.source + "/" + theme.raw.saver + "?" + theme.revision : ""

    // ── what the person chose ──
    property var chosen: ({})
    readonly property bool on: chosen.on !== false
    readonly property bool always: chosen.always === true                                // also without «stay awake»
    readonly property int wait: Math.max(30, Math.min(3600, chosen.wait ?? 120))         // seconds
    readonly property real light: Math.max(0, Math.min(1, chosen.light ?? .2))           // the brightness it does not go over; 0, it is not touched
    function set(change) { chosen = Object.assign({}, chosen, change); file.setText(JSON.stringify(chosen) + "\n"); if (!on) stop() }

    // ── what is seen ── the ones the theme offers (`saverChoices`); which one, the theme finds in `kept.saver.show`
    readonly property var choices: present ? (theme.raw.saverChoices ?? []).map(c => ({id: c.id, name: theme.text(c.name), about: c.about ? theme.text(c.about) : "", picture: c.picture ? "file://" + theme.source + "/" + c.picture : ""})) : []
    readonly property string choice: choices.some(c => c.id === theme.kept.saver?.show) ? theme.kept.saver.show : choices[0]?.id ?? ""
    function choose(id) { if (!choices.some(c => c.id === id)) return false; theme.keep("saver", Object.assign({}, theme.kept.saver, {show: id})); return true }

    // ── when ──
    property bool showing: false
    property bool trying: false                 // only to see it: it goes after a while
    property string broken: ""
    readonly property bool awake: nakar.system.awake.on
    readonly property bool watching: Mpris.players.values.some(p => p.isPlaying && /firefox|chrom|brave|librewolf|zen|opera|vivaldi|mpv|vlc|haruna|nakar.player/i.test(p.desktopEntry + " " + p.identity))
    readonly property bool busy: nakar.effort.covered || nakar.captureApi.recording || nakar.moments.now !== "" || watching
    readonly property bool listening: present && on && (awake || always) && !busy
    onListeningChanged: if (!listening && !trying) stop()
    onPresentChanged: if (!present) stop()
    // «Stay awake» holds the usual idle back, so while it is on only the hands of the person count
    Variants {
        model: root.listening ? [(root.awake ? "all:" : "own:") + root.wait] : []
        IdleMonitor {
            required property string modelData
            respectInhibitors: modelData.startsWith("own")
            timeout: Number(modelData.split(":")[1])
            onIsIdleChanged: if (isIdle) root.start(false); else if (!root.trying) root.stop()
        }
    }
    function start(only) {
        if (!present || showing || (only !== true && !listening)) return false
        trying = only === true; showing = true
        const b = nakar.system.brightness
        if (!trying && light > 0 && b.present && b.level > light) { set({before: b.level}); b.set(light) }
        return true
    }
    function stop() { showing = false; trying = false; giveBack() }
    function giveBack() {
        const b = nakar.system.brightness, before = chosen.before
        if (!before || !b.present) return
        // changed by hand in the meantime: that is what the person wants
        if (Math.abs(b.level - light) < .03) b.set(before)
        set({before: undefined})
    }
    function failed() { console.warn("Theme: could not draw the screensaver"); broken = theme.raw.saver; stop() } // untranslated
    Connections { target: root.theme; function onRevisionChanged() { root.broken = ""; root.stop() } }
    Timer { interval: 15000; running: root.trying; onTriggered: root.stop() }
    // the desktop fell while it was dimmed
    readonly property bool lit: nakar.system.brightness.present
    onLitChanged: if (lit && !showing) giveBack()

    FileView {
        id: file
        path: root.nakar.prefs.cfgDir + "/saver.json"
        blockLoading: true; printErrors: false; atomicWrites: true; watchChanges: true
        onFileChanged: reload()
        onLoaded: try { const o = JSON.parse(text()); if (o && typeof o === "object" && !Array.isArray(o)) root.chosen = o } catch (e) { }
    }
    function snapshot() { return {present, on, always, wait, light, choices, choice, listening, busy, showing, trying} }
}
