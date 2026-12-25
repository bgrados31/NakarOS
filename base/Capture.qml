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
    property string mode: "zone"           // zone | window | screen | record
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

    // Recording in progress (`nakar record`)
    property bool recording: false
    property bool recordFinished: false
    property int recordSeconds: 0
    property string recordPath: ""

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
            // Brief pause so the closed panel disappears from the compositor before freezing.
            prepTimer.restart()
        }
    }

    function cancel() {
        countTimer.stop()
        prepTimer.stop()
        countdown = 0
        active = false
        cleanupFrozen()
    }

    function cycleDelay() {
        const opts = [0, 3, 5, 10]
        delay = opts[(opts.indexOf(delay) + 1) % opts.length]
    }

    function launchAction() {
        if (!interactive && pendingMode === "screen") {
            runShot(["screen", "--copy"], true)
        } else if (!interactive && pendingMode === "window") {
            runShot(["window", "--copy"], true)
        } else {
            mode = pendingMode
            const scr = Quickshell.screens?.[0]?.name ?? ""
            frozenScreen = scr
            freezeProc.command = scr
                ? [root.bin, "desktop", "capture", "freeze", "--screen", scr]
                : [root.bin, "desktop", "capture", "freeze"]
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
                    root.runShot(["crop", r.path, String(z.x), String(z.y), String(z.w), String(z.h), "--scale", String(r.scale || 1), "--screen", repeatFreeze.targetScreen || "", "--copy"], false)
                } else {
                    root.showErrorToast((r && r.error) || qsTr("Couldn't repeat the last area"))
                }
            }
        }
    }

    function commitZone(x, y, w, h, screenName, screenScale) {
        active = false
        const sc = screenScale || frozenScale || 1
        const src = frozenPath
        frozenPath = ""
        if (mode === "record") {
            if (src) Quickshell.execDetached([bin, "desktop", "capture", "delete", src])
            startRecording(screenName, x, y, w, h, recordAudio)
            return
        }
        runShot(["crop", src, String(Math.round(x)), String(Math.round(y)), String(Math.max(2, Math.round(w))), String(Math.max(2, Math.round(h))), "--scale", String(sc), "--screen", screenName || "", "--copy"], false)
    }

    function commitWindow(uuid) {
        active = false
        cleanupFrozen()
        const args = uuid ? ["window", uuid, "--copy"] : ["window", "--copy"]
        runShot(args, false)
    }

    function commitScreen(screenName) {
        active = false
        cleanupFrozen()
        if (mode === "record") {
            startRecording(screenName, 0, 0, 0, 0, recordAudio)
            return
        }
        const args = screenName ? ["screen", screenName, "--copy"] : ["screen", "--copy"]
        runShot(args, false)
    }

    function runShot(args, direct) {
        const proc = shotRunner.createObject(root, { args: args })
        proc.running = true
    }

    function showImageToast(res) {
        toast = {
            kind: "image",
            path: res.path,
            width: res.width || 0,
            height: res.height || 0,
            saved: res.saved === true,
            copied: res.copied === true,
            msg: res.copied ? qsTr("Copied to clipboard") : qsTr("Screenshot ready")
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
    function startRecording(screenName, x, y, w, h, audio) {
        if (recording) return
        const outName = screenName || (Quickshell.screens[0]?.name ?? "")
        const geom = (w > 1 && h > 1) ? (Math.round(x) + "," + Math.round(y) + " " + Math.round(w) + "x" + Math.round(h)) : ""
        recordSeconds = 0
        recordPath = ""
        recordFinished = false
        recording = true
        recProc.command = [bin, "record", outName, geom, audio ? "true" : "false"]
        recProc.running = true
    }

    function stopRecording() {
        if (!recording || !recProc.running) return
        recProc.signal(15)
    }

    function status() {
        return {
            active: active,
            mode: mode,
            delay: delay,
            countdown: countdown,
            recording: recording,
            recordSeconds: recordSeconds,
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
    Timer { id: recClock; interval: 1000; repeat: true; running: root.recording; onTriggered: root.recordSeconds++ }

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
                } else if (ev.phase === "saved") {
                    root.recordFinished = true
                    root.recording = false
                    root.recordPath = ev.path || ""
                    root.toast = {
                        kind: "video",
                        path: ev.path || "",
                        width: 0, height: 0,
                        saved: true, copied: false,
                        msg: qsTr("Recording saved to Videos/Recordings")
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
            property var args: []
            command: [root.bin, "desktop", "capture"].concat(args)
            stdout: StdioCollector {
                onStreamFinished: {
                    let r = null
                    try { r = JSON.parse(text) } catch (e) {}
                    if (r && r.ok && r.path) root.showImageToast(r)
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
