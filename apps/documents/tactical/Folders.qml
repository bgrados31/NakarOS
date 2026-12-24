import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// Source folders for documents, like mastery slots: one selected, with counts on each.
Column {
    id: folders
    required property var app
    readonly property var xdg: app.places.xdg
    readonly property var all: app.listing.all
    readonly property var list: [["", "TODAS LAS CARPETAS"], [xdg.DOWNLOAD, "DESCARGAS"], [xdg.DOCUMENTS, "DOCUMENTOS"], [xdg.DESKTOP, "ESCRITORIO"]]
    readonly property real one: Math.min(140, (height - 3 * spacing) / 4)
    spacing: 6
    Repeater {
        model: folders.list
        Item {
            id: slot
            required property var modelData
            readonly property bool on: folders.app.listing.folder === modelData[0]
            readonly property int n: modelData[0] ? folders.all.filter(e => e.path.startsWith(modelData[0] + "/")).length : folders.all.length
            width: folders.width; height: folders.one
            Rectangle { anchors.fill: parent; color: slot.on ? Theme.fade(Theme.teal, 0.2) : Theme.creamA(mouse.containsMouse ? 0.08 : 0.04) }
            Rectangle { width: 3; height: parent.height; color: slot.on ? Theme.teal : "transparent" }
            Shape {
                anchors.fill: parent; opacity: 0.16; visible: slot.height > 70
                ShapePath { strokeWidth: 1; strokeColor: slot.on ? Theme.teal : Theme.cream; fillColor: "transparent"; PathSvg { readonly property real w: slot.width; readonly property real h: slot.height - 22; path: "M10 8 L" + (w * 0.24) + " " + (h * 0.34) + " M" + (w - 10) + " 8 L" + (w * 0.76) + " " + (h * 0.34) + " M10 " + (h - 8) + " L" + (w * 0.24) + " " + (h * 0.7) + " M" + (w - 10) + " " + (h - 8) + " L" + (w * 0.76) + " " + (h * 0.7) } }
            }
            Text { anchors.horizontalCenter: parent.horizontalCenter; y: (parent.height - 22 - height) / 2; text: slot.modelData[1]; color: slot.on ? Theme.teal : Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 22; color: slot.on ? Theme.fade(Theme.teal, 0.3) : Theme.creamA(0.06)
                Text { anchors.centerIn: parent; text: Format.plural(slot.n, "ARCHIVO", "ARCHIVOS"); color: slot.on ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8 }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: folders.app.listing.folder = slot.modelData[0] }
        }
    }
}
