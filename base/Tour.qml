// The tour: Nako shows the real desktop, dark except for what is being explained. Here, which steps there are and what each one does; TourSlot.qml draws it.
// `nakar desktop tour` opens it: by itself the first time someone signs in (nix/nakaros.nix) and any time from the launcher.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    property bool active: false
    property int step: 0
    property bool tried: false               // completed what was suggested in this step
    property string person: ""               // what the user's name is, if the computer knows it
    readonly property var now: steps[step]
    property var slots: ({})                 // the bar and the dock: each knows where its own items are

    // zone: what gets lit [window, spot] · then: what follows after trying it · done: already tried it · dim: how dark it gets
    readonly property var steps: [
        {id: "hello", mood: "happy", act: "greet", text: person ? qsTr("Hi, %1! I'm %2, the crab who lives in your computer. Shall I show you around? It takes a minute.").arg(person).arg(brain.cfg.name)
            : qsTr("Hi! I'm %1, the crab who lives in your computer. Shall I show you around? It takes a minute.").arg(brain.cfg.name)},
        {id: "nako", act: "occur", dim: .5, text: qsTr("First of all, make me *your own*: my name, my colour and how I sound.")},
        {id: "mode", act: "look", dim: .22, text: qsTr("Which do you prefer? Look behind me: it changes right away.")},
        {id: "background", act: "celebrate", dim: .16, text: qsTr("Now, a *wallpaper*. Later you can use any photo of yours.")},
        {id: "house", zone: ["bar", "center"], act: "point", text: qsTr("Up here is *where I live*. Tap me and tell me what you need: an alarm, opening an app, turning up the volume… Next to me, *the time and your notifications*.")},
        {id: "control", zone: ["bar", "control"], act: "point", text: qsTr("This corner has *Wi-Fi, sound and brightness*. Go on, tap it."), done: () => nakar.panel === "control", open: () => nakar.show("control"),
            then: qsTr("That's it! Drag the bars to turn volume and brightness up or down, and tap a button to switch it on or off.")},
        {id: "dock", zone: ["dock", "bar"], act: "point", text: qsTr("Down here, *your apps*. The ones you open show up on their own, and with the *right button* you can pin your favourites.")},
        {id: "start", zone: ["dock", "start"], act: "point", text: qsTr("And this is *Start*. Tap it, or press the *Win* key."), done: () => nakar.launcherOpen, open: () => { nakar.panel = ""; nakar.launcherOpen = true }, zoneThen: ["launcher", "sheet"],
            then: qsTr("*Type* what you're looking for and I'll find it: apps, files, settings… I even do sums.")},
        {id: "keys", act: "wink", sign: "idea", text: qsTr("The shortcuts are the ones you already know. With *these five* you'll fly.")},
        {id: "end", mood: "happy", act: "clap", text: qsTr("And that's it! You can change everything in *Settings* whenever you like. I'm going back to the bar: if you need me, tap me.")}
    ]
    readonly property bool showing: tried && !!now.then      // shows what was opened
    readonly property string text: showing ? now.then : now.text
    readonly property bool waiting: active && !!now.done && !tried        // the user can click what is lit

    function start(at) {
        if (nakar.theme.entry) return false
        if (active) return true
        nakar.panel = ""; nakar.launcherOpen = false
        who.running = true
        step = Math.max(0, steps.findIndex(s => s.id === at)); tried = false; active = true
        brain.remember({met: true, day: Qt.formatDate(new Date(), "yyyy-MM-dd")})
        return true
    }
    function go(n) {
        if (n < 0) return
        if (n >= steps.length) return stop()
        tried = false; nakar.panel = ""; nakar.launcherOpen = false; step = n
    }
    // "Next" on a step to try that has not been tried yet: opens it for the user
    function next() { if (waiting) now.open(); else go(step + 1) }
    function back() { go(step - 1) }
    signal leaving()                         // says goodbye: TourSlot calls `end` once it is no longer visible
    function stop() { if (!active) return; tried = false; nakar.panel = ""; nakar.launcherOpen = false; leaving() }
    function end() { brain.sandy = true; active = false; step = 0; tried = false }
    readonly property bool did: active && !!now.done && now.done()
    onDidChanged: Qt.callLater(sync)
    function sync() { if (did) tried = true; else if (tried && active) go(step + 1) }       // closed it: already seen

    // Choices about Nako are saved just like in settings
    property var pending: ({})
    function put(patch) { pending = Object.assign({}, pending, patch, patch.chirp ? {chirp: Object.assign({}, pending.chirp, patch.chirp)} : {}); if (!save.running) flush() }
    function flush() { save.what = JSON.stringify(pending); pending = ({}); save.running = true }
    Process {
        id: save
        property string what: ""
        command: [root.nakar.bin, "settings", "mascot", "apply"]; stdinEnabled: true
        onStarted: { write(what + "\n"); stdinEnabled = false }
        onExited: { stdinEnabled = true; if (Object.keys(root.pending).length) root.flush() }
    }
    Process {
        id: who
        command: ["getent", "passwd", Quickshell.env("USER") || "-"]
        stdout: StdioCollector { onStreamFinished: root.person = (text.split(":")[4] || "").split(",")[0].trim().split(/\s+/)[0] }
    }

    // Where the highlighted area sits on screen
    function where() {
        const z = showing && now.zoneThen ? now.zoneThen : now.zone
        return z ? slots[z[0]]?.zone(z[1]) ?? null : null
    }
    function snapshot() { return {active: active, step: now.id, tried: tried, waiting: waiting, zone: where() ? [where().x, where().y, where().width, where().height].map(Math.round) : null} }
}
