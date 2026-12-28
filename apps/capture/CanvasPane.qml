// Interactive canvas shared by both faces of the annotation editor.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var app

    readonly property real fitScale: Math.min((width - 32) / Math.max(1, app.imgWidth), (height - 32) / Math.max(1, app.imgHeight), 2.5)
    readonly property real drawW: Math.max(1, Math.round(app.imgWidth * fitScale))
    readonly property real drawH: Math.max(1, Math.round(app.imgHeight * fitScale))
    readonly property real drawX: Math.round((width - drawW) / 2)
    readonly property real drawY: Math.round((height - drawH) / 2)

    Connections {
        target: root.app
        function onCanvasDirty() { overlay.requestPaint() }
        function onDraftOpChanged() { overlay.requestPaint() }
        function onCropRectChanged() { overlay.requestPaint() }
    }

    Rectangle {
        x: root.drawX - 1; y: root.drawY - 1
        width: root.drawW + 2; height: root.drawH + 2
        color: "#000000"
        border { width: 1; color: Theme.lineA(0.24) }
    }

    Image {
        id: baseImg
        x: root.drawX; y: root.drawY
        width: root.drawW; height: root.drawH
        source: root.app.filePath ? ("file://" + root.app.filePath) : ""
        cache: false; smooth: true; mipmap: true
        onStatusChanged: {
            if (status === Image.Ready && implicitWidth > 0 && implicitHeight > 0) {
                root.app.imgWidth = implicitWidth
                root.app.imgHeight = implicitHeight
                overlay.requestPaint()
            }
        }
    }

    Canvas {
        id: overlay
        x: root.drawX; y: root.drawY
        width: root.drawW; height: root.drawH
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()

        function drawOne(ctx, op, sx, sy) {
            ctx.save()
            if (op.kind === "redact") {
                const rx = op.x * sx, ry = op.y * sy, rw = op.w * sx, rh = op.h * sy
                if (op.mode === "solid") {
                    ctx.fillStyle = op.color || "#0f1115"
                    ctx.fillRect(rx, ry, rw, rh)
                } else {
                    const step = Math.max(6, Math.round((op.block || 14) * sx))
                    for (let py = ry; py < ry + rh; py += step) {
                        for (let px = rx; px < rx + rw; px += step) {
                            const dark = (Math.floor((px - rx) / step) + Math.floor((py - ry) / step)) % 2 === 0
                            ctx.fillStyle = dark ? "#2a2f38" : "#444c59"
                            ctx.fillRect(px, py, Math.min(step, rx + rw - px), Math.min(step, ry + rh - py))
                        }
                    }
                    ctx.strokeStyle = "rgba(255,255,255,0.45)"
                    ctx.lineWidth = 1
                    ctx.strokeRect(rx, ry, rw, rh)
                }
            } else if (op.kind === "highlight" && op.points && op.points.length >= 2) {
                ctx.globalAlpha = 0.44
                ctx.strokeStyle = op.color || "#ffe042"
                ctx.lineWidth = (op.width || 24) * sx
                ctx.lineCap = "round"; ctx.lineJoin = "round"
                ctx.beginPath()
                ctx.moveTo(op.points[0][0] * sx, op.points[0][1] * sy)
                for (let i = 1; i < op.points.length; i++) ctx.lineTo(op.points[i][0] * sx, op.points[i][1] * sy)
                ctx.stroke()
            } else if (op.kind === "line" && op.points && op.points.length >= 2) {
                ctx.strokeStyle = op.color || "#ff4d4f"
                ctx.lineWidth = Math.max(1.5, (op.width || 4) * sx)
                ctx.lineCap = "round"; ctx.lineJoin = "round"
                ctx.beginPath()
                ctx.moveTo(op.points[0][0] * sx, op.points[0][1] * sy)
                for (let i = 1; i < op.points.length; i++) ctx.lineTo(op.points[i][0] * sx, op.points[i][1] * sy)
                ctx.stroke()
            } else if (op.kind === "arrow") {
                const x1 = op.x1 * sx, y1 = op.y1 * sy, x2 = op.x2 * sx, y2 = op.y2 * sy
                const dx = x2 - x1, dy = y2 - y1, len = Math.hypot(dx, dy)
                if (len > 2) {
                    const ux = dx / len, uy = dy / len
                    const lw = Math.max(2, (op.width || 4) * sx)
                    const head = Math.min(len * 0.65, Math.max(12, lw * 4.2))
                    const wing = head * 0.56
                    const bx = x2 - ux * head, by = y2 - uy * head
                    ctx.strokeStyle = op.color || "#ff4d4f"
                    ctx.fillStyle = op.color || "#ff4d4f"
                    ctx.lineWidth = lw; ctx.lineCap = "round"
                    ctx.beginPath()
                    ctx.moveTo(x1, y1); ctx.lineTo(bx + ux * head * 0.25, by + uy * head * 0.25); ctx.stroke()
                    ctx.beginPath()
                    ctx.moveTo(x2, y2); ctx.lineTo(bx - uy * wing, by + ux * wing); ctx.lineTo(bx + uy * wing, by - ux * wing); ctx.closePath(); ctx.fill()
                }
            } else if (op.kind === "rect") {
                ctx.strokeStyle = op.color || "#ff4d4f"
                ctx.lineWidth = Math.max(1.5, (op.width || 4) * sx)
                ctx.strokeRect(op.x * sx, op.y * sy, op.w * sx, op.h * sy)
            } else if (op.kind === "ellipse") {
                ctx.strokeStyle = op.color || "#ff4d4f"
                ctx.lineWidth = Math.max(1.5, (op.width || 4) * sx)
                ctx.beginPath(); ctx.ellipse(op.x * sx, op.y * sy, op.w * sx, op.h * sy); ctx.stroke()
            } else if (op.kind === "number") {
                const cx = op.x * sx, cy = op.y * sy, r = Math.max(11, ((op.size || 30) * 0.5) * sx)
                ctx.fillStyle = op.color || "#ff4d4f"
                ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.fill()
                ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 2; ctx.stroke()
                ctx.fillStyle = "#ffffff"
                ctx.font = "bold " + Math.round(r * 1.15) + "px sans-serif" // untranslated
                ctx.textAlign = "center"; ctx.textBaseline = "middle"
                ctx.fillText(String(op.n), cx, cy + 1)
            }
            ctx.restore()
        }

        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)
            const sx = width / Math.max(1, root.app.imgWidth)
            const sy = height / Math.max(1, root.app.imgHeight)
            for (const op of root.app.ops) drawOne(ctx, op, sx, sy)
            if (root.app.draftOp) {
                if (root.app.draftOp.kind === "crop") {
                    const c = root.app.draftOp
                    ctx.fillStyle = "rgba(0,0,0,0.48)"
                    ctx.fillRect(0, 0, width, c.y * sy)
                    ctx.fillRect(0, (c.y + c.h) * sy, width, height - (c.y + c.h) * sy)
                    ctx.fillRect(0, c.y * sy, c.x * sx, c.h * sy)
                    ctx.fillRect((c.x + c.w) * sx, c.y * sy, width - (c.x + c.w) * sx, c.h * sy)
                    ctx.strokeStyle = "#ff6b4a"; ctx.lineWidth = 2
                    ctx.strokeRect(c.x * sx, c.y * sy, c.w * sx, c.h * sy)
                } else {
                    drawOne(ctx, root.app.draftOp, sx, sy)
                }
            }
            if (root.app.cropRect && (!root.app.draftOp || root.app.draftOp.kind !== "crop")) {
                const c = root.app.cropRect
                ctx.fillStyle = "rgba(0,0,0,0.52)"
                ctx.fillRect(0, 0, width, c.y * sy)
                ctx.fillRect(0, (c.y + c.h) * sy, width, height - (c.y + c.h) * sy)
                ctx.fillRect(0, c.y * sy, c.x * sx, c.h * sy)
                ctx.fillRect((c.x + c.w) * sx, c.y * sy, width - (c.x + c.w) * sx, c.h * sy)
                ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 2
                ctx.strokeRect(c.x * sx, c.y * sy, c.w * sx, c.h * sy)
            }
        }
    }

    // Text labels visible on the canvas
    Repeater {
        model: root.app.ops.filter(o => o.kind === "text")
        Item {
            required property var modelData
            x: root.drawX + modelData.x * root.fitScale
            y: root.drawY + modelData.y * root.fitScale
            width: tLbl.implicitWidth + 14; height: tLbl.implicitHeight + 8
            Rectangle { anchors.fill: parent; radius: 6; color: modelData.bg || "#cc101418" }
            Text {
                id: tLbl; anchors.centerIn: parent
                text: modelData.text; textFormat: Text.PlainText
                color: modelData.color || "#ffffff"
                font { family: Theme.ui; pixelSize: Math.max(10, Math.round((modelData.size || 20) * root.fitScale)); weight: Font.Bold }
            }
        }
    }

    // Text input positioned over the clicked point
    Rectangle {
        visible: root.app.textEdit !== null
        x: Math.max(root.drawX + 4, Math.min(root.drawX + root.drawW - width - 4, root.drawX + (root.app.textEdit?.x ?? 0) * root.fitScale))
        y: Math.max(root.drawY + 4, Math.min(root.drawY + root.drawH - height - 4, root.drawY + (root.app.textEdit?.y ?? 0) * root.fitScale))
        width: 220; height: 38; radius: 10
        color: "#ee14181e"; border { width: 2; color: root.app.activeColor }
        TextInput {
            id: inlineText
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
            verticalAlignment: Text.AlignVCenter; clip: true; selectByMouse: true
            color: "#ffffff"; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font { family: Theme.ui; pixelSize: 14; weight: Font.Bold }
            onVisibleChanged: if (visible) { text = ""; forceActiveFocus() }
            onTextChanged: if (root.app.textEdit) root.app.textEdit.text = text
            onAccepted: root.app.commitText(text)
            Keys.onEscapePressed: root.app.textEdit = null
        }
    }

    // Mouse handler for drawing with all tools
    MouseArea {
        x: root.drawX; y: root.drawY; width: root.drawW; height: root.drawH
        cursorShape: root.app.tool === "text" ? Qt.IBeamCursor : root.app.tool === "erase" ? Qt.PointingHandCursor : Qt.CrossCursor
        property real sx: 0
        property real sy: 0
        function toImgX(vx) { return Math.max(0, Math.min(root.app.imgWidth, vx / Math.max(0.01, root.fitScale))) }
        function toImgY(vy) { return Math.max(0, Math.min(root.app.imgHeight, vy / Math.max(0.01, root.fitScale))) }

        onPressed: e => {
            if (root.app.textEdit) root.app.commitText(inlineText.text)
            const ix = toImgX(e.x), iy = toImgY(e.y)
            sx = ix; sy = iy
            const t = root.app.tool
            if (t === "number") {
                root.app.pushOp({ kind: "number", x: ix, y: iy, n: root.app.nextNumber, color: root.app.activeColor, size: Math.max(26, root.app.strokeWidth * 7) })
            } else if (t === "text") {
                root.app.textEdit = { x: ix, y: iy, text: "" }
            } else if (t === "arrow") {
                root.app.draftOp = { kind: "arrow", x1: ix, y1: iy, x2: ix, y2: iy, color: root.app.activeColor, width: root.app.strokeWidth }
            } else if (t === "erase") {
                root.app.eraseAt(ix, iy, 8 / Math.max(0.01, root.fitScale))
            } else if (t === "rect" || t === "ellipse") {
                root.app.draftOp = { kind: t, x: ix, y: iy, w: 0, h: 0, color: root.app.activeColor, width: root.app.strokeWidth }
            } else if (t === "redact") {
                root.app.draftOp = { kind: "redact", x: Math.round(ix), y: Math.round(iy), w: 0, h: 0, mode: root.app.redactMode, block: 16, color: "#0f1115" }
            } else if (t === "highlight") {
                root.app.draftOp = { kind: "highlight", points: [[ix, iy]], color: root.app.activeColor === "#ff4d4f" ? "#ffe042" : root.app.activeColor, width: Math.max(18, root.app.strokeWidth * 5) }
            } else if (t === "line") {
                root.app.draftOp = { kind: "line", points: [[ix, iy]], color: root.app.activeColor, width: root.app.strokeWidth }
            } else if (t === "crop") {
                root.app.draftOp = { kind: "crop", x: ix, y: iy, w: 0, h: 0 }
            }
        }
        onPositionChanged: e => {
            const d = root.app.draftOp
            if (!pressed || !d) return
            let ix = toImgX(e.x), iy = toImgY(e.y)
            if ((e.modifiers & Qt.ShiftModifier) && (d.kind === "rect" || d.kind === "ellipse")) {      // a square, a circle
                const side = Math.min(Math.abs(ix - sx), Math.abs(iy - sy))
                ix = sx + Math.sign(ix - sx) * side; iy = sy + Math.sign(iy - sy) * side
            }
            if (d.kind === "arrow") {
                root.app.draftOp = Object.assign({}, d, { x2: ix, y2: iy })
            } else if (d.kind === "rect" || d.kind === "ellipse" || d.kind === "crop") {
                root.app.draftOp = Object.assign({}, d, { x: Math.min(sx, ix), y: Math.min(sy, iy), w: Math.abs(ix - sx), h: Math.abs(iy - sy) })
            } else if (d.kind === "redact") {
                root.app.draftOp = Object.assign({}, d, { x: Math.round(Math.min(sx, ix)), y: Math.round(Math.min(sy, iy)), w: Math.round(Math.abs(ix - sx)), h: Math.round(Math.abs(iy - sy)) })
            } else if (d.kind === "highlight" || d.kind === "line") {
                root.app.draftOp = Object.assign({}, d, { points: d.points.concat([[ix, iy]]) })
            }
        }
        onReleased: {
            const d = root.app.draftOp
            root.app.draftOp = null
            if (!d) return
            if (d.kind === "crop") {
                root.app.applyCrop(d)
            } else if ((d.kind === "rect" || d.kind === "ellipse" || d.kind === "redact") && d.w >= 4 && d.h >= 4) {
                root.app.pushOp(d)
            } else if (d.kind === "arrow" && Math.hypot(d.x2 - d.x1, d.y2 - d.y1) >= 4) {
                root.app.pushOp(d)
            } else if ((d.kind === "highlight" || d.kind === "line") && d.points.length >= 2) {
                root.app.pushOp(d)
            }
        }
    }
}
