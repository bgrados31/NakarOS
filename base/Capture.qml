// Screenshot and screen recording controller. Uses `nakar desktop capture` (ScreenShot2) and `nakar record`.
import QtCore
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"

    property bool active: false            // fullscreen selector open
    property string mode: "zone"           // zone | window | screen | free (drawn by hand) | text (to read it), and to record: record (an area) | record-window | record-screen
    readonly property bool video: mode.startsWith("record")
    readonly property string target: mode === "record" ? "zone" : mode.replace("record-", "")
    readonly property bool area: ["zone", "free", "text"].includes(target)      // something is going to be marked, whatever for
    function aim(what, video) { if ((video ?? root.video) && (what === "free" || what === "text")) { if (video === undefined) video = false; else what = "zone" } mode = !(video ?? root.video) ? what : what === "zone" ? "record" : "record-" + what }
    property int delay: 0                  // 0, 3, 5, 10 seconds
    property int countdown: 0              // countdown in progress
    property string pendingMode: "zone"
    property bool interactive: true        // if false, capture directly without opening the selector

    property string frozenPath: ""
    property string frozenScreen: ""
    property int frozenWidth: 0
    property int frozenHeight: 0
    property real frozenScale: 1
    property var lastZone: null            // {x, y, w, h, screen}
    property bool recordAudio: true
    property bool recordMic: false         // the voice of whoever is there: only when asked for
    readonly property bool micReady: nakar.system.sound.micPresent

    // What the person prefers, and it stays: keeping each picture in Pictures by itself, and being able to correct the area before taking it
    property bool autosave: true
    property bool careful: false
    function prefer(what) { Object.assign(root, what); tastes.setText(JSON.stringify({autosave: autosave, careful: careful})) }
    FileView {
        id: tastes
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/capture.json"
        printErrors: false; blockLoading: true; atomicWrites: true
        onLoaded: { try { const s = JSON.parse(text()); root.autosave = s.autosave !== false; root.careful = s.careful === true } catch (e) {} }
    }

    // Recording in progress (`nakar record`)
    property bool recording: false
    property bool recordFinished: false
    property bool recordPaused: false
    property int recordSeconds: 0
    property string recordPath: ""
    // For a theme that draws the recorder: the keys show it first, with what to record still to choose; `lead` seconds pass between choosing and
    // recording; and its controls, {y, height} on the desktop, are known by their place to leave them out of the video
    readonly property bool drawn: nakar.theme.draws.includes("recorder")
    property bool offering: false
    onDrawnChanged: if (!drawn) { offering = false; lead = 0; controls = null }
    property int lead: 0
    property var controls: null
    property var soon: null                // {screen, what}: chosen, and counting down
    readonly property string folder: String(StandardPaths.writableLocation(StandardPaths.PicturesLocation)).replace("file://", "") + "/Capturas"      // where they are kept

    // Corner thumbnail after capturing or recording
    property var toast: null               // {kind, path, width, height, saved, copied, msg}

    function activeScreenObj() {
        const screens = Quickshell.screens
        if (!screens || !screens.length) return null
        if (frozenScreen) {
            const m = screens.find(s => s.name === frozenScreen)
            if (m) return m
        }
        return screens[0]
    }

    // The colour under the pointer, picked with a drop on the screen: it ends up in the clipboard
    function pickColor() { if (!drop.running) drop.running = true }
    Process {
        id: drop
        command: ["busctl", "--user", "--json=short", "--timeout=120", "call", "org.kde.KWin", "/ColorPicker", "org.kde.kwin.ColorPicker", "pick"]
        stdout: StdioCollector { id: dropped }
        onExited: code => {
            if (code) return                 // Escape, or a right click
            let c = 0; try { c = JSON.parse(dropped.text).data.flat(2)[0] } catch (e) { return }
            const hex = "#" + (c & 0xffffff).toString(16).padStart(6, "0").toUpperCase()
            Quickshell.execDetached(["wl-copy", "--", hex])
            root.nakar.notices.raise({id: "color", app: qsTr("Color"), appId: "", icon: "color-picker", title: hex, body: qsTr("Copied to the clipboard"), main: false, actions: []}, () => {})
        }
    }

    function showErrorToast(msg) {
        toast = {
            kind: "error",
            path: "",
            width: 0, height: 0,
            saved: false, copied: false,
            msg: msg || qsTr("Couldn't complete the operation")
        }
        toastTimer.restart()
    }

    function cleanupFrozen() {
        if (!frozenPath) return
        const p = frozenPath
        frozenPath = ""
        Quickshell.execDetached([bin, "desktop", "capture", "delete", p])
    }

    Component.onCompleted: loadLastZone()

    function loadLastZone() {
        lastZoneProc.running = false
        lastZoneProc.running = true
    }

    function start(what, delaySec, direct) {
        if (recording && what === "record") { stopRecording(); return }      // the same keys that start it
        if (soon && what === "record") { cancel(); return }
        if (what === "record" && drawn && direct === undefined) { nakar.panel = ""; offering = !offering; return }
        const open = nakar.panel !== "" || nakar.launcherOpen || nakar.switcherOpen || nakar.overviewOpen || active || countdown > 0 || toast !== null
        dismissToast()              // or the one before would be in the picture
        nakar.panel = ""
        nakar.launcherOpen = false
        nakar.switcherOpen = false
        nakar.overviewOpen = false
        cancel()
        pendingMode = what || "zone"
        interactive = direct !== true
        const d = delaySec !== undefined ? Number(delaySec) : delay
        loadLastZone()
        if (d > 0) {
            countdown = d
            countTimer.restart()
        } else {
            // Brief pause so what was open disappears from the compositor before freezing; with nothing open, none
            prepTimer.interval = open ? 220 : 1
            prepTimer.restart()
        }
    }

    function cancel() {
        countTimer.stop()
        prepTimer.stop()
        countdown = 0
        active = false
        soon = null
        cleanupFrozen()
    }

    // From the picker: it goes away for a few seconds, so that a menu can be opened, and comes back
    function later(seconds) { start(mode, seconds) }

    function cycleDelay() {
        const opts = [0, 3, 5, 10]
        delay = opts[(opts.indexOf(delay) + 1) % opts.length]
    }

    function launchAction() {
        if (soon) { const it = soon; soon = null; record(it.screen, it.what); return }
        if (!interactive && pendingMode === "screen") {
            runShot(["screen", "--copy"])
        } else if (!interactive && pendingMode === "window") {
            runShot(["window", "--copy"])
        } else if (!interactive && pendingMode === "record-screen") {
            startRecording("", "")
        } else {
            mode = pendingMode
            freezeProc.command = [root.bin, "desktop", "capture", "freeze", "--screen", "here"]
            freezeProc.running = false
            freezeProc.running = true
        }
    }

    function repeatLastZone() {
        if (!lastZone || !(lastZone.w > 1 && lastZone.h > 1)) {
            showErrorToast(qsTr("No saved area yet"))
            return
        }
        nakar.panel = ""
        dismissToast()
        cancel()
        repeatWait.restart()
    }
    Timer {
        id: repeatWait; interval: 220
        onTriggered: {
            const screens = Quickshell.screens || []
            const wanted = root.lastZone?.screen || ""
            const exists = wanted && screens.some(s => s.name === wanted)
            const targetScr = exists ? wanted : (screens[0]?.name ?? "")
            repeatFreeze.targetScreen = targetScr
            repeatFreeze.fallbackUsed = !!(wanted && !exists)
            repeatFreeze.command = targetScr
                ? [root.bin, "desktop", "capture", "freeze", "--screen", targetScr]
                : [root.bin, "desktop", "capture", "freeze"]
            repeatFreeze.running = false
            repeatFreeze.running = true
        }
    }
    Process {
        id: repeatFreeze
        property string targetScreen: ""
        property bool fallbackUsed: false
        stdout: StdioCollector {
            onStreamFinished: {
                let r = null
                try { r = JSON.parse(text) } catch (e) {}
                if (r && r.ok && r.path && root.lastZone) {
                    const z = root.lastZone
                    root.runShot(["crop", r.path, String(z.x), String(z.y), String(z.w), String(z.h), "--scale", String(r.scale || 1), "--screen", repeatFreeze.targetScreen || "", "--copy"])
                } else {
                    root.showErrorToast((r && r.error) || qsTr("Couldn't repeat the last area"))
                }
            }
        }
    }

    // `then`: what to do with it afterwards ("annotate", or "read" its text instead of keeping it). `shape`: the points of a line drawn by hand
    function commitZone(x, y, w, h, screenName, screenScale, then, shape) {
        active = false
        const sc = screenScale || frozenScale || 1
        const src = frozenPath
        frozenPath = ""
        if (video) {
            if (src) Quickshell.execDetached([bin, "desktop", "capture", "delete", src])
            startRecording(screenName, Math.round(x) + "," + Math.round(y) + " " + Math.round(w) + "x" + Math.round(h))
            return
        }
        runShot(["crop", src, String(Math.round(x)), String(Math.round(y)), String(Math.max(2, Math.round(w))), String(Math.max(2, Math.round(h))), "--scale", String(sc), "--screen", screenName || ""]
            .concat(shape?.length ? ["--shape", shape.map(p => p[0].toFixed(1) + "," + p[1].toFixed(1)).join(" ")] : [], then === "read" || target === "text" ? ["--read"] : ["--copy"]), then)
    }

    function commitWindow(uuid) {
        active = false
        cleanupFrozen()
        if (video) {
            if (uuid) startRecording("", "window=" + uuid)
            return
        }
        const args = uuid ? ["window", uuid, "--copy"] : ["window", "--copy"]
        runShot(args)
    }

    function commitScreen(screenName) {
        active = false
        if (!video && frozenPath) {          // the picker would still be in a new one
            const src = frozenPath
            frozenPath = ""
            runShot(["screen", "--from", src, "--copy"])
            return
        }
        cleanupFrozen()
        if (video) {
            startRecording(screenName, "")
            return
        }
        const args = screenName ? ["screen", screenName, "--copy"] : ["screen", "--copy"]
        runShot(args)
    }

    function runShot(args, then) {
        const reads = args.includes("--read")
        const proc = shotRunner.createObject(root, { args: args.concat(autosave && !reads ? ["--save"] : []), then: reads ? "read" : then || "" })
        proc.running = true
    }

    // The text there was in the picture, already in the clipboard
    function tellText(r) {
        const said = (r?.text ?? "").trim()
        nakar.notices.raise({id: "text", app: qsTr("Capture"), appId: "", icon: "edit-copy", title: r?.ok !== true ? r?.error || qsTr("Couldn't read the text") : said ? qsTr("Text copied") : qsTr("There is no text there"), body: said, main: false, actions: []}, () => {})
    }
    function readToast() {
        if (!toast?.path) return
        const p = actionRunner.createObject(root, {args: ["read", toast.path], onDone: r => root.tellText(r)})
        p.running = true
    }
    // To the trash, from where it can come back; one that was not kept yet is simply forgotten
    function deleteToast() {
        if (toast?.path && toast.saved) Quickshell.execDetached([bin, "files", "trash", toast.path])
        dismissToast()
    }

    function showImageToast(res) {
        toast = {
            kind: "image",
            path: res.path,
            width: res.width || 0,
            height: res.height || 0,
            saved: res.saved === true,
            copied: res.copied === true,
            msg: res.copied && res.saved ? qsTr("Copied and saved") : res.copied ? qsTr("Copied to clipboard") : qsTr("Screenshot ready")
        }
        toastTimer.restart()
        loadLastZone()
    }

    function updateToast(patch) {
        if (!toast) return
        toast = Object.assign({}, toast, patch)
    }

    function pauseToast() { toastTimer.stop() }
    function resumeToast() { if (toast) toastTimer.restart() }

    function copyToast() {
        if (!toast || !toast.path) return
        const p = actionRunner.createObject(root, {
            args: ["copy", toast.path],
            onDone: r => updateToast({ copied: r.ok === true, msg: r.ok ? qsTr("Copied to clipboard") : (r.error || qsTr("Couldn't copy")) })
        })
        p.running = true
    }

    function saveToast() {
        if (!toast || !toast.path) return
        const p = actionRunner.createObject(root, {
            args: ["save", toast.path],
            onDone: r => {
                if (r.ok && r.path) updateToast({ saved: true, path: r.path, msg: qsTr("Saved to Pictures/Screenshots") })
                else updateToast({ msg: r.error || qsTr("Couldn't save") })
            }
        })
        p.running = true
    }

    function annotateToast() {
        if (!toast || !toast.path) return
        const path = toast.path
        dismissToast()
        Quickshell.execDetached([bin, "app", "capture", path])
    }

    function dismissToast() {
        toastTimer.stop()
        toast = null
    }

    // ── recording with `nakar record` ──
    // `what`: an area "X,Y WxH", a window "window=ID", or nothing for the whole screen
    function startRecording(screenName, what) {
        if (recording) return
        if (lead > 0) { soon = {screen: screenName, what: what}; countdown = lead; countTimer.restart() } else record(screenName, what)
    }
    function record(screenName, what) {
        const outName = screenName || (Quickshell.screens[0]?.name ?? "")
        recordSeconds = 0
        recordPath = ""
        recordFinished = false
        recordPaused = false
        recording = true
        const engine = Quickshell.env("NAKAR_RECORDER")
        recProc.command = (engine ? [engine] : [bin, "record"]).concat([outName, what, String(recordAudio), String(recordMic && micReady)])
        recProc.environment = {NAKAR_CONTROLS: controls ? controls.y + "," + controls.height : null}
        recProc.running = true
    }

    function stopRecording() {
        if (!recording || !recProc.running) return
        recProc.signal(15)
    }
    function pauseRecording() { if (recording && recordPath && recProc.running) recProc.signal(10) }      // and again, to go on

    function status() {
        return {
            active: active,
            mode: mode,
            delay: delay,
            countdown: countdown,
            recording: recording,
            offering: offering,
            soon: soon !== null,
            recordSeconds: recordSeconds,
            paused: recordPaused,
            mic: recordMic,
            autosave: autosave,
            careful: careful,
            screen: frozenScreen,
            lastZone: lastZone,
            toast: toast
        }
    }

    Timer {
        id: countTimer; interval: 1000; repeat: true
        onTriggered: {
            if (--root.countdown <= 0) {
                countTimer.stop()
                root.launchAction()
            }
        }
    }
    Timer { id: prepTimer; interval: 220; onTriggered: root.launchAction() }
    Timer { id: toastTimer; interval: 11000; onTriggered: root.toast = null }
    Timer { id: recClock; interval: 1000; repeat: true; running: root.recording && root.recordPath !== "" && !root.recordPaused; onTriggered: root.recordSeconds++ }

    Process {
        id: lastZoneProc
        command: [root.bin, "desktop", "capture", "last-zone"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text)
                    if (r.ok && r.zone) root.lastZone = r.zone
                } catch (e) {}
            }
        }
    }

    Process {
        id: freezeProc
        command: [root.bin, "desktop", "capture", "freeze"]
        stdout: StdioCollector {
            onStreamFinished: {
                let r = null
                try { r = JSON.parse(text) } catch (e) {}
                if (r && r.ok && r.path) {
                    root.frozenPath = r.path
                    root.frozenWidth = r.width || 0
                    root.frozenHeight = r.height || 0
                    root.frozenScale = r.scale || 1
                    root.frozenScreen = r.screen || (Quickshell.screens?.[0]?.name ?? "")
                    root.active = true
                } else {
                    root.showErrorToast((r && r.error) || qsTr("Couldn't freeze the screen"))
                }
            }
        }
    }

    Process {
        id: recProc
        stdout: SplitParser {
            onRead: line => {
                let ev
                try { ev = JSON.parse(line) } catch (e) { return }
                if (ev.phase === "recording") {
                    root.recordPath = ev.path || ""
                } else if (ev.phase === "paused" || ev.phase === "resumed") {
                    root.recordPaused = ev.phase === "paused"
                } else if (ev.phase === "saved") {
                    root.recordFinished = true
                    root.recording = false
                    root.recordPath = ev.path || ""
                    root.toast = {
                        kind: "video",
                        path: ev.path || "",
                        width: 0, height: 0,
                        saved: true, copied: false,
                        msg: qsTr("Saved to Videos/Recordings")
                    }
                    toastTimer.restart()
                } else if (ev.phase === "error") {
                    root.recordFinished = true
                    root.recording = false
                    root.showErrorToast(ev.detail || qsTr("Couldn't finish recording"))
                }
            }
        }
        onExited: code => {
            if (root.recording) {
                root.recording = false
                if (!root.recordFinished) {
                    root.showErrorToast(qsTr("Recording ended unexpectedly"))
                }
            }
        }
    }

    Component {
        id: shotRunner
        Process {
            id: shot
            property var args: []
            property string then: ""
            command: [root.bin, "desktop", "capture"].concat(args)
            stdout: StdioCollector {
                onStreamFinished: {
                    let r = null
                    try { r = JSON.parse(text) } catch (e) {}
                    if (shot.then === "read") root.tellText(r)
                    else if (shot.then === "annotate" && r?.path) Quickshell.execDetached([root.bin, "app", "capture", r.path])
                    else if (r && r.ok && r.path) root.showImageToast(r)
                    else root.showErrorToast((r && r.error) || qsTr("Couldn't take screenshot"))
                }
            }
            onExited: destroy()
        }
    }

    Component {
        id: actionRunner
        Process {
            property var args: []
            property var onDone: null
            command: [root.bin, "desktop", "capture"].concat(args)
            stdout: StdioCollector {
                onStreamFinished: {
                    let r = { ok: false }
                    try { r = JSON.parse(text) } catch (e) {}
                    if (onDone) onDone(r)
                }
            }
            onExited: destroy()
        }
    }
}
