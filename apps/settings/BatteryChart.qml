import QtQuick
import Nakar.Parts

// 24-hour battery usage chart. Only repaints when points or theme change (0 % CPU while idle).
Item {
    id: chart
    property var points: []
    implicitWidth: 420
    implicitHeight: 156

    onPointsChanged: canvas.requestPaint()
    Connections {
        target: Theme
        function onDarkChanged() { canvas.requestPaint(); }
        function onReadyChanged() { canvas.requestPaint(); }
    }

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            var ctx = getContext("2d");
            ctx.clearRect(0, 0, width, height);
            var padL = 36, padR = 12, padT = 12, padB = 24;
            var w = Math.max(40, width - padL - padR);
            var h = Math.max(40, height - padT - padB);

            // Rejilla 0 / 50 / 100 %
            ctx.font = "11px " + Theme.ui;
            ctx.textAlign = "right";
            ctx.textBaseline = "middle";
            var levels = [100, 50, 0];
            for (var i = 0; i < levels.length; i++) {
                var py = padT + h * (1 - levels[i] / 100);
                ctx.strokeStyle = Qt.rgba(Theme.cream.r, Theme.cream.g, Theme.cream.b, 0.12);
                ctx.lineWidth = 1;
                ctx.beginPath();
                ctx.moveTo(padL, py);
                ctx.lineTo(padL + w, py);
                ctx.stroke();
                ctx.fillStyle = Theme.muted;
                ctx.fillText(levels[i] + "%", padL - 6, py);
            }

            // Time labels
            ctx.textAlign = "center";
            ctx.textBaseline = "top";
            ctx.fillStyle = Theme.muted;
            ctx.fillText("-24 h", padL + 16, padT + h + 6);
            ctx.fillText("-12 h", padL + w / 2, padT + h + 6);
            ctx.fillText(qsTr("Now"), padL + w - 16, padT + h + 6);

            var pts = chart.points || [];
            if (pts.length < 2) {
                ctx.fillStyle = Theme.muted;
                ctx.textAlign = "center";
                ctx.textBaseline = "middle";
                ctx.fillText(qsTr("Not enough data from the last 24 hours yet"), padL + w / 2, padT + h / 2);
                return;
            }

            var minT = pts[0].ts;
            var maxT = pts[pts.length - 1].ts;
            var span = Math.max(1, maxT - minT);
            var coords = [];
            for (var j = 0; j < pts.length; j++) {
                var x = padL + ((pts[j].ts - minT) / span) * w;
                var pct = Math.max(0, Math.min(100, Number(pts[j].percent) || 0));
                var y = padT + h * (1 - pct / 100);
                coords.push({ x: x, y: y, chg: !!pts[j].charging });
            }

            // Soft fill under the curve
            var acc = Theme.angular ? Theme.teal : Theme.red;
            var grad = ctx.createLinearGradient(0, padT, 0, padT + h);
            grad.addColorStop(0, Qt.rgba(acc.r, acc.g, acc.b, 0.32));
            grad.addColorStop(1, Qt.rgba(acc.r, acc.g, acc.b, 0.02));
            ctx.fillStyle = grad;
            ctx.beginPath();
            ctx.moveTo(coords[0].x, padT + h);
            for (var k = 0; k < coords.length; k++) ctx.lineTo(coords[k].x, coords[k].y);
            ctx.lineTo(coords[coords.length - 1].x, padT + h);
            ctx.closePath();
            ctx.fill();

            // Trazo principal
            ctx.strokeStyle = acc;
            ctx.lineWidth = 2.2;
            ctx.lineJoin = "round";
            ctx.beginPath();
            ctx.moveTo(coords[0].x, coords[0].y);
            for (var m = 1; m < coords.length; m++) ctx.lineTo(coords[m].x, coords[m].y);
            ctx.stroke();

            // Punto final
            var last = coords[coords.length - 1];
            ctx.fillStyle = acc;
            ctx.beginPath();
            ctx.arc(last.x, last.y, 4, 0, Math.PI * 2);
            ctx.fill();
        }
    }
}
