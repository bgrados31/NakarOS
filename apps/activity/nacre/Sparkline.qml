import QtQuick
import Nakar.Parts

// Last-minute sparkline (30 samples every 2 s). Only repaints when new data arrives (0 frames at rest).
Item {
    id: chart
    property var values: []
    property real maxValue: 100            // 0 = auto-scale to the visible maximum
    property color ink: Theme.red
    height: 72
    width: parent ? parent.width : 0

    Rectangle {
        anchors.fill: parent
        radius: Theme.r(12)
        color: Theme.creamA(Theme.dark ? 0.04 : 0.035)
        border.width: 1
        border.color: Theme.creamA(0.06)
    }

    Canvas {
        id: canvas
        anchors { fill: parent; margins: 6 }
        renderTarget: Canvas.FramebufferObject
        onPaint: {
            const ctx = getContext("2d");
            const w = width, h = height;
            ctx.clearRect(0, 0, w, h);
            const arr = chart.values || [];
            if (arr.length < 2 || w <= 4 || h <= 4) return;

            let top = chart.maxValue;
            if (top <= 0) {
                top = 1;
                for (let i = 0; i < arr.length; i++) if (arr[i] > top) top = arr[i];
                top = top * 1.15;
            }

            // Subtle reference lines (50 %)
            ctx.strokeStyle = Qt.rgba(Theme.cream.r, Theme.cream.g, Theme.cream.b, 0.08);
            ctx.lineWidth = 1;
            ctx.beginPath();
            ctx.moveTo(0, Math.round(h * 0.5) + 0.5);
            ctx.lineTo(w, Math.round(h * 0.5) + 0.5);
            ctx.stroke();

            const step = w / Math.max(1, 29);
            const startX = w - (arr.length - 1) * step;

            // Fill under the curve
            ctx.beginPath();
            for (let i = 0; i < arr.length; i++) {
                const x = startX + i * step;
                const y = h - Math.min(1, Math.max(0, Number(arr[i] || 0) / top)) * (h - 4) - 2;
                if (i === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            }
            ctx.lineTo(startX + (arr.length - 1) * step, h);
            ctx.lineTo(startX, h);
            ctx.closePath();
            ctx.fillStyle = Qt.rgba(chart.ink.r, chart.ink.g, chart.ink.b, Theme.dark ? 0.22 : 0.14);
            ctx.fill();

            // Trazo principal
            ctx.beginPath();
            for (let i = 0; i < arr.length; i++) {
                const x = startX + i * step;
                const y = h - Math.min(1, Math.max(0, Number(arr[i] || 0) / top)) * (h - 4) - 2;
                if (i === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            }
            ctx.strokeStyle = chart.ink;
            ctx.lineWidth = 2;
            ctx.lineJoin = "round";
            ctx.lineCap = "round";
            ctx.stroke();
        }
    }

    onValuesChanged: canvas.requestPaint()
    onInkChanged: canvas.requestPaint()
    onWidthChanged: canvas.requestPaint()
    onHeightChanged: canvas.requestPaint()
}
