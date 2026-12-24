import QtQuick
import Nakar.Parts

// Crisp QR code drawn from the module matrix returned by `nakar settings network qr`.
Item {
    id: qr
    property int gridSize: 0
    property var modules: []
    implicitWidth: 200
    implicitHeight: 200

    onModulesChanged: canvas.requestPaint()
    onGridSizeChanged: canvas.requestPaint()

    Rectangle {
        anchors.fill: parent
        radius: Theme.angular ? 0 : 14
        color: "#ffffff"
        border.width: 1
        border.color: Theme.creamA(0.18)

        Canvas {
            id: canvas
            anchors.fill: parent
            anchors.margins: 12
            onPaint: {
                var ctx = getContext("2d");
                ctx.fillStyle = "#ffffff";
                ctx.fillRect(0, 0, width, height);
                var n = qr.gridSize;
                var mods = qr.modules;
                if (!n || !mods || mods.length < n * n) return;
                var cell = Math.floor(Math.min(width, height) / n);
                if (cell < 1) cell = 1;
                var ox = Math.floor((width - cell * n) / 2);
                var oy = Math.floor((height - cell * n) / 2);
                ctx.fillStyle = "#0b121a";
                for (var r = 0; r < n; r++) {
                    for (var c = 0; c < n; c++) {
                        if (mods[r * n + c]) ctx.fillRect(ox + c * cell, oy + r * cell, cell, cell);
                    }
                }
            }
        }
    }
}
