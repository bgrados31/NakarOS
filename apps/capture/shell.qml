//@ pragma AppId org.nakar.capture
import QtCore
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre
import "tactical" as Tactical

// Screenshot annotation editor: arrow, text, highlight, irreversible redact, number, rectangle, ellipse, stroke, eraser, crop, undo/redo, and copying the text of the picture.
AppWindow {
    id: win
    title: filePath ? qsTr("%1 · Annotate screenshot").arg(Format.baseName(filePath)) : qsTr("Annotate screenshot")
    implicitWidth: 1120; implicitHeight: 740

    property string filePath: ""
    property string savedPath: ""
    property int imgWidth: 1
    property int imgHeight: 1

    // The tool in use: arrow | text | highlight | redact | number | rect | ellipse | line | erase | crop
    property string tool: "arrow"
    property string redactMode: "solid"        // solid | pixelate (solid by default: truly irreversible)
    property string activeColor: "#ff4d4f"
    property int strokeWidth: 4
    property var palette: ["#ff4d4f", "#ff8a3d", "#ffe042", "#2ecc71", "#3b82f6", "#ffffff", "#111318"]

    // Operation history in actual image coordinates
    property var ops: []
    property var past: []                      // what `ops` was before each change, to undo it
    property var redoStack: []
    property var cropRect: null                // {x, y, w, h} in actual pixels
    property var draftOp: null                 // in-progress operation while dragging
    property var textEdit: null                // {x, y, text} text currently being typed

    property bool busy: false
    property bool dirty: ops.length > 0 || cropRect !== null

    readonly property int nextNumber: {
        let maxN = 0
        for (const op of ops) if (op.kind === "number" && op.n > maxN) maxN = op.n
        return maxN + 1
    }

    signal canvasDirty()

    function say(t, bad) { if (t) toast.show(t, bad) }

    function change(next) {
        past = past.concat([ops])
        ops = next
        redoStack = []
        canvasDirty()
    }
    function pushOp(op) { change(ops.concat([op])) }

    // The one drawn there, the last on top: a click with the eraser takes it away
    function strokeAt(x, y, slack) {
        const near = (px, py, a, b) => { const dx = b[0] - a[0], dy = b[1] - a[1], l = dx * dx + dy * dy, k = l ? Math.max(0, Math.min(1, ((px - a[0]) * dx + (py - a[1]) * dy) / l)) : 0; return Math.hypot(px - a[0] - k * dx, py - a[1] - k * dy) }
        for (let i = ops.length - 1; i >= 0; i--) {
            const o = ops[i], d = slack + (o.width || 0) / 2, inside = x >= o.x - d && x <= o.x + o.w + d && y >= o.y - d && y <= o.y + o.h + d
            if (o.kind === "arrow" && near(x, y, [o.x1, o.y1], [o.x2, o.y2]) <= d + 6) return i
            if (o.points && o.points.some((p, k) => near(x, y, p, o.points[k + 1] ?? p) <= d)) return i
            if (o.kind === "number" && Math.hypot(x - o.x, y - o.y) <= o.size / 2 + slack) return i
            if (o.kind === "text" && x >= o.x - slack && y >= o.y - slack && x <= o.x + o.text.length * o.size * .6 + 18 + slack && y <= o.y + o.size * 1.3 + 10 + slack) return i
            if ((o.kind === "redact" || o.kind === "rect" || o.kind === "ellipse") && inside) return i
        }
        return -1
    }
    function eraseAt(x, y, slack) { const i = strokeAt(x, y, slack); if (i >= 0) change(ops.filter((o, k) => k !== i)) }

    // Another screenshot: this one steps aside, so that it is not in the picture
    function another() { win.minimized = true; Quickshell.execDetached(win.nakar("desktop", "area")) }

    function readText() {
        if (!filePath || reader.running) return
        reader.command = win.nakar("desktop", "capture", "read", filePath)
        reader.running = true
    }
    Process {
        id: reader
        stdout: StdioCollector {
            onStreamFinished: {
                let r = {}
                try { r = JSON.parse(text) } catch (e) {}
                win.say(!r.ok ? qsTr("Couldn't read the text") : r.text ? qsTr("Text copied") : qsTr("There is no text there"), !r.ok)
            }
        }
    }

    function undo() {
        if (textEdit) { textEdit = null; return }
        if (!past.length) {
            if (cropRect) { cropRect = null; canvasDirty(); say(qsTr("Crop cleared")) }
            return
        }
        redoStack = redoStack.concat([ops])
        ops = past[past.length - 1]
        past = past.slice(0, -1)
        canvasDirty()
    }

    function redo() {
        if (!redoStack.length) return
        past = past.concat([ops])
        ops = redoStack[redoStack.length - 1]
        redoStack = redoStack.slice(0, -1)
        canvasDirty()
    }

    function commitText(txt) {
        if (!textEdit) return
        const clean = String(txt ?? "").trim()
        if (clean) {
            pushOp({ kind: "text", x: textEdit.x, y: textEdit.y, text: clean, color: activeColor, bg: "#cc101418", size: Math.max(18, strokeWidth * 5) })
        }
        textEdit = null
    }

    function applyCrop(rect) {
        if (!rect || rect.w < 8 || rect.h < 8) return
        cropRect = { x: Math.round(rect.x), y: Math.round(rect.y), w: Math.round(rect.w), h: Math.round(rect.h) }
        tool = "arrow"
        canvasDirty()
        say(qsTr("Crop ready (%1 × %2)").arg(cropRect.w).arg(cropRect.h))
    }

    function clearCrop() {
        cropRect = null
        canvasDirty()
    }

    function exportImage(copyToo, destPath, afterCb) {
        if (!filePath || busy) return
        if (textEdit) commitText(textEdit.text)
        busy = true
        const hasText = ops.some(o => o.kind === "text")
        // Beside the one it comes from; if that one was never kept, where the screenshots are
        const folder = filePath.startsWith((Quickshell.env("XDG_RUNTIME_DIR") || "/run/") + "/") ? String(StandardPaths.writableLocation(StandardPaths.PicturesLocation)).replace("file://", "") + "/Capturas" : filePath.replace(/\/[^/]*$/, "")
        const out = destPath || savedPath || (folder + "/Captura-" + Qt.formatDateTime(new Date(), "yyyy-MM-dd-HHmmss") + "-anotada.png")
        const runExport = overlayPath => {
            const payload = {
                source: filePath,
                output: out,
                crop: cropRect,
                ops: ops,
                text_overlay: overlayPath || null
            }
            exportProc.copyAfter = copyToo
            exportProc.overlayTemp = overlayPath || ""
            exportProc.targetOut = out
            exportProc.afterCb = afterCb || null
            exportProc.payload = JSON.stringify(payload)
            exportProc.command = win.nakar("desktop", "capture", "annotate").concat(copyToo ? ["--copy"] : [])
            exportProc.running = true
        }
        if (hasText && textOverlayBox.width > 0 && textOverlayBox.height > 0) {
            const tmp = (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-text-" + Date.now() + ".png"
            textOverlayBox.grabToImage(res => {
                if (res && res.saveToFile(tmp)) runExport(tmp)
                else runExport("")
            }, Qt.size(win.imgWidth, win.imgHeight))
        } else {
            runExport("")
        }
    }

    function saveFile() {
        exportImage(false, "", null)
    }

    function copyAndSave() {
        const tmp = (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-copy-" + Date.now() + ".png"
        exportImage(true, savedPath || tmp, null)
    }

    // Hidden full-resolution layer to rasterize text labels with system fonts
    Item {
        id: textOverlayBox
        visible: true
        opacity: 0.001     // invisible on screen, but still renderable in grabToImage
        width: win.imgWidth; height: win.imgHeight
        x: -win.imgWidth - 100; y: -win.imgHeight - 100
        Repeater {
            model: win.ops.filter(o => o.kind === "text")
            Item {
                required property var modelData
                x: modelData.x; y: modelData.y
                width: lbl.implicitWidth + 18; height: lbl.implicitHeight + 10
                Rectangle {
                    anchors.fill: parent; radius: 8
                    color: modelData.bg || "#cc101418"
                }
                Text {
                    id: lbl
                    anchors.centerIn: parent
                    text: modelData.text; textFormat: Text.PlainText
                    color: modelData.color || "#ffffff"
                    font { family: Theme.ui; pixelSize: Math.round(modelData.size || 20); weight: Font.Bold }
                }
            }
        }
    }

    Process {
        id: exportProc
        property string payload: ""
        property bool copyAfter: false
        property string overlayTemp: ""
        property string targetOut: ""
        property var afterCb: null
        stdinEnabled: true
        onStarted: { write(payload); stdinEnabled = false }
        stdout: StdioCollector {
            onStreamFinished: {
                win.busy = false
                if (exportProc.overlayTemp) Quickshell.execDetached(["rm", "-f", "--", exportProc.overlayTemp])
                let r = { ok: false }
                try { r = JSON.parse(text) } catch (e) {}
                if (r.ok) {
                    if (!exportProc.copyAfter) win.savedPath = r.path || exportProc.targetOut
                    win.say(exportProc.copyAfter ? qsTr("Copied with annotations") : qsTr("Saved to %1").arg(Format.baseName(r.path || exportProc.targetOut)))
                    if (exportProc.afterCb) exportProc.afterCb(r)
                } else {
                    win.say(r.error || qsTr("Couldn't save screenshot"), true)
                }
            }
        }
        onExited: {
            stdinEnabled = true
            win.busy = false
        }
    }

    IpcHandler {
        target: "capture"
        function open(path: string): void { win.filePath = path; win.ops = []; win.past = []; win.redoStack = []; win.cropRect = null }
        function status(): string { return JSON.stringify({ file: win.filePath, tool: win.tool, ops: win.ops.length, crop: win.cropRect, saved: win.savedPath }) }
    }

    // Global window keyboard shortcuts (independent of which control has focus)
    Shortcut { sequence: "Ctrl+Z"; enabled: !win.textEdit; onActivated: win.undo() }
    Shortcut { sequence: "Ctrl+Shift+Z"; enabled: !win.textEdit; onActivated: win.redo() }
    Shortcut { sequence: "Ctrl+Y"; enabled: !win.textEdit; onActivated: win.redo() }
    Shortcut { sequence: "Ctrl+S"; enabled: !win.textEdit; onActivated: win.saveFile() }
    Shortcut { sequence: "Ctrl+C"; enabled: !win.textEdit; onActivated: win.copyAndSave() }
    Shortcut { sequence: "1"; enabled: !win.textEdit; onActivated: win.tool = "arrow" }
    Shortcut { sequence: "2"; enabled: !win.textEdit; onActivated: win.tool = "text" }
    Shortcut { sequence: "3"; enabled: !win.textEdit; onActivated: win.tool = "highlight" }
    Shortcut { sequence: "4"; enabled: !win.textEdit; onActivated: win.tool = "redact" }
    Shortcut { sequence: "5"; enabled: !win.textEdit; onActivated: win.tool = "number" }
    Shortcut { sequence: "6"; enabled: !win.textEdit; onActivated: win.tool = "rect" }
    Shortcut { sequence: "7"; enabled: !win.textEdit; onActivated: win.tool = "line" }
    Shortcut { sequence: "8"; enabled: !win.textEdit; onActivated: win.tool = "crop" }
    Shortcut { sequence: "9"; enabled: !win.textEdit; onActivated: win.tool = "ellipse" }
    Shortcut { sequence: "0"; enabled: !win.textEdit; onActivated: win.tool = "erase" }
    Shortcut { sequence: "Ctrl+N"; enabled: !win.textEdit; onActivated: win.another() }
    Shortcut { sequence: "Ctrl+T"; enabled: !win.textEdit; onActivated: win.readText() }
    Shortcut { sequence: "Escape"; enabled: !win.textEdit; onActivated: win.quit() }

    Loader {
        id: face
        anchors.fill: parent
        readonly property string which: Theme.ready ? Theme.face : ""
        onWhichChanged: if (which) setSource(which + "/Face.qml", { app: win })
        Component.onCompleted: if (which && !item) setSource(which + "/Face.qml", { app: win })
    }

    Toast { id: toast; x: parent.width / 2 - width / 2; y: parent.height - height - 24 }

    Component.onCompleted: {
        const f = Quickshell.env("NAKAR_FILE")
        if (f) filePath = f
    }
}
