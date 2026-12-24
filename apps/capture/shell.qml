//@ pragma AppId org.nakar.capture
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre
import "tactical" as Tactical

// Screenshot annotation editor: arrow, text, highlight, irreversible redact, number, rectangle, stroke, crop, and undo/redo.
AppWindow {
    id: win
    title: filePath ? qsTr("%1 · Annotate screenshot").arg(Format.baseName(filePath)) : qsTr("Annotate screenshot")
    implicitWidth: 1120; implicitHeight: 740

    property string filePath: ""
    property string savedPath: ""
    property int imgWidth: 1
    property int imgHeight: 1

    // Herramienta activa: arrow | text | highlight | redact | number | rect | line | crop
    property string tool: "arrow"
    property string redactMode: "solid"        // solid | pixelate (solid by default: truly irreversible)
    property string activeColor: "#ff4d4f"
    property int strokeWidth: 4
    property var palette: ["#ff4d4f", "#ff8a3d", "#ffe042", "#2ecc71", "#3b82f6", "#ffffff", "#111318"]

    // Operation history in actual image coordinates
    property var ops: []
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

    function pushOp(op) {
        ops = ops.concat([op])
        redoStack = []
        canvasDirty()
    }

    function undo() {
        if (textEdit) { textEdit = null; return }
        if (!ops.length) {
            if (cropRect) { cropRect = null; canvasDirty(); say(qsTr("Crop cleared")) }
            return
        }
        const last = ops[ops.length - 1]
        ops = ops.slice(0, ops.length - 1)
        redoStack = redoStack.concat([last])
        canvasDirty()
    }

    function redo() {
        if (!redoStack.length) return
        const last = redoStack[redoStack.length - 1]
        redoStack = redoStack.slice(0, redoStack.length - 1)
        ops = ops.concat([last])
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
        const out = destPath || savedPath || (win.homeDir + "/Imágenes/Capturas/Captura-" + Qt.formatDateTime(new Date(), "yyyy-MM-dd-HHmmss") + "-anotada.png")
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
        function open(path: string): void { win.filePath = path; win.ops = []; win.redoStack = []; win.cropRect = null }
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
