// The moments of a theme: what fills the screen when entering the session, when the desktop is loaded again and when leaving. The theme
// draws them (`moments` in theme.json) and each one can be turned off in Settings. They never decide anything: if one fails or takes too
// long, the computer goes on.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    readonly property var theme: nakar.theme
    readonly property var kinds: ["enter", "reload", "leave"]
    property var off: ({})                   // {theme: ["leave"]}, what the person turned off
    property var broken: ({})                // views that could not be drawn, until the theme is loaded again
    function named(folder) { return folder.split("/").pop() }
    function has(kind, raw, folder) {
        const f = folder ?? theme.source, id = named(f)
        return typeof (raw ?? theme.raw).moments?.[kind] === "string" && !(off[id] ?? []).includes(kind) && !broken[f + kind]
    }

    property string now: ""                  // "enter", "reload" or "leave" while it is on screen
    property string what: ""                 // when leaving: "shutdown", "reboot" or "logout"
    property bool trying: false              // only to see it, from Settings
    property bool over: false                // the theme has finished: when leaving, the screen stays covered until the session ends
    property bool ready: false               // the desktop is already there behind
    property url view
    property color back: "#000000"           // the color of the theme it belongs to, which may not be here yet
    property string from: ""
    property int turn: 0
    property bool curtained: false           // the view covers the screen by itself, and says when
    property string last: ""                 // the last one shown

    function play(kind, how, only, raw, folder) {
        const t = raw ?? theme.raw, f = folder ?? theme.source
        if (now || !kinds.includes(kind)) return false
        if (only === true ? typeof t.moments?.[kind] !== "string" : !has(kind, t, f)) return false
        what = how || (kind === "leave" ? "shutdown" : ""); trying = only === true; over = false; ready = false
        from = f; view = "file://" + f + "/" + t.moments[kind] + "?" + ++turn
        back = (theme.night && t.dark?.colors?.surface) || t.colors?.surface || "#000000"
        now = kind; last = kind; return true
    }
    // The theme says it is over, or time ran out, or a key was pressed
    function finish() {
        if (!now || over) return
        over = true
        if (theme.held) theme.release()
        if (now === "leave" && !trying) { if (stays && what !== "logout" && !leaving) { leaving = true; hurry.restart(); photo() } else go() }
    }
    // What it was showing stays on screen while the computer turns off, if the theme wants: a picture of it, for whoever draws that. It is quick or it is not done
    readonly property bool stays: signedIn && (theme.raw.moments?.off?.layers ?? []).some(l => l.from === "leave")
    readonly property string picture: Quickshell.env("XDG_RUNTIME_DIR") + "/nakar-left.png"
    property bool leaving: false
    signal photo()
    function taken(well) { if (!leaving) return; if (well) left.running = true; else go() }
    function go() { leaving = false; hurry.stop(); nakar.system.session.go(what, true) }
    Process { id: left; command: [root.nakar.bin, "desktop", "themes", "screens-left", root.picture]; onExited: if (root.leaving) root.go() }
    Timer { id: hurry; interval: 1800; onTriggered: root.go() }
    function close() { if (theme.held) theme.release(); opening = false; now = ""; what = ""; trying = false; over = false; ready = false }
    function failed() {
        console.warn("Theme: could not draw the moment", now) // untranslated
        broken = Object.assign({}, broken, {[from + now]: true})
        finish(); if (now !== "leave" || trying) close()
    }

    // ── leaving: the service asks whoever draws the desktop, no matter which button it was ──
    readonly property bool curtain: has("leave")
    readonly property bool there: nakar.service.there
    function offer() { if (there) nakar.service.call("session.curtain", {on: curtain}) }
    onCurtainChanged: offer()
    onThereChanged: offer()
    readonly property string asked: nakar.service.state.leaving?.what ?? ""
    onAskedChanged: {
        if (asked) {
            if (now) close()
            if (play("leave", asked)) nakar.service.call("session.seen", {})
        } else if (now === "leave" && !trying && !over) close()
    }
    Connections {
        target: nakar.service
        function onFailed(name) { if (root.now === "leave" && name.startsWith("session.")) root.close() }      // it could not be turned off: the desktop is back
    }

    // ── loading: another theme, or the same one again. It covers first, and only then does the desktop change ──
    function gate(raw, folder) {
        const left = {}
        for (const k in broken) if (!k.startsWith(folder)) left[k] = true
        broken = left
        return !pending && play("reload", "", false, raw, folder)
    }
    Component.onCompleted: { theme.gate = gate; Qt.callLater(enter) }
    Timer { running: root.now !== "" && !!root.theme.held; interval: root.curtained ? 1200 : 420; onTriggered: root.theme.release() }

    // ── before and after the desktop: the computer draws those by itself, from what is left prepared here ──
    readonly property string outside: known ? JSON.stringify([theme.source, theme.raw.moments?.boot, theme.raw.moments?.off, theme.raw.moments?.menu, off[named(theme.source)]]) : ""
    onOutsideChanged: if (outside && signedIn) { keeperRetries = 0; later.restart() }
    property int keeperRetries: 0
    Timer { id: later; interval: 1500; onTriggered: keeper.running = true }
    Timer { id: keeperRetry; interval: 10000; onTriggered: if (root.outside && root.signedIn) keeper.running = true }
    Process {
        id: keeper
        command: [root.nakar.bin, "desktop", "themes", "screens"]
        stderr: SplitParser { onRead: line => { if (line.trim()) console.warn("Screens:", line) } }
        onExited: code => { if (code !== 0 && root.keeperRetries < 2) { root.keeperRetries++; keeperRetry.restart() } }
    }

    // ── entering: once per session; if the desktop starts again, it is a reload ──
    FileView {
        id: mark
        path: root.signedIn ? Quickshell.env("XDG_RUNTIME_DIR") + "/nakar-entered" : ""
        printErrors: false; blockLoading: true
    }
    readonly property bool signedIn: Quickshell.env("NAKAR_SESSION") === "1"
    property bool pending: signedIn
    readonly property bool known: theme.source !== "" && prefs.known
    // The bar and the dock wait for it, so that they do not peek out first; but never for long
    property bool late: false
    property bool opening: false             // it has been asked for, but it is not painted yet
    readonly property bool waiting: (pending || opening) && !late
    Timer { running: root.pending || root.opening; interval: 2500; onTriggered: root.late = true }
    onKnownChanged: Qt.callLater(enter)      // the folder of the theme is known just before its contents
    function enter() {
        if (!pending || !known) return
        pending = false
        const again = mark.text() !== ""
        mark.setText("1"); opening = play(again ? "reload" : "enter")
    }
    Timer { running: root.now !== "" && root.now !== "leave" && !root.theme.held; interval: root.theme.entry ? 2600 : 900; onTriggered: root.ready = true }
    // It never stays: the most each one can last
    Timer { running: root.now !== "" && !root.over; interval: root.now === "leave" ? 6500 : 8000; onTriggered: root.finish() }
    // Already over and still here: something stopped it
    Timer { running: root.now !== "" && root.over; interval: root.now === "leave" && !root.trying ? 12000 : 1500; onTriggered: root.close() }

    FileView {
        id: prefs
        property bool known: false
        path: root.nakar.prefs.cfgDir + "/moments.json"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { root.off = JSON.parse(text()).off ?? {} } catch (e) { root.off = {} } known = true }
        onLoadFailed: { root.off = {}; known = true }
    }
    function snapshot() { return {theme: named(theme.source), has: kinds.filter(k => has(k)), now, what, over, trying, ready, last, late} }
}
