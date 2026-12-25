import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// The folders of the documents, like mastery slots: the chosen one lit, and how many there are in each on the strip below.
Column {
    id: folders
    required property var app
    readonly property var xdg: app.places.xdg
    readonly property var all: app.listing.all
    readonly property var list: [["", qsTr("All folders")], [xdg.DOWNLOAD, qsTr("Downloads")], [xdg.DOCUMENTS, qsTr("Documents")], [xdg.DESKTOP, qsTr("Desktop")]]
    spacing: 6; clip: true
    Repeater {
        model: folders.list
        Item {
            id: slot
            required property var modelData
            readonly property bool on: folders.app.listing.folder === modelData[0]
            readonly property bool hot: mouse.containsMouse
            readonly property int n: modelData[0] ? folders.all.filter(e => e.path.startsWith(modelData[0] + "/")).length : folders.all.length
            readonly property int strip: height >= 90 ? 26 : 0
            readonly property bool line: height < 64          // too short for two lines: name on the left, number on the right
            readonly property color green: Theme.mix(Theme.nav, Theme.teal, 0.2)
            readonly property color word: on ? Theme.mix(Theme.teal, Theme.nav, 0.18) : hot ? Theme.cream : Theme.mix(Theme.muted, Theme.white, 0.2)
            width: folders.width; height: Math.max(24, Math.floor((folders.height - 3 * folders.spacing) / 4))
            Rectangle {
                id: body
                width: parent.width; height: parent.height - slot.strip
                color: Theme.mix(Theme.panel, Theme.white, slot.hot ? 0.05 : 0.02); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.04)
                Rectangle { visible: slot.on; anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Theme.fade(slot.green, 0.85) } GradientStop { position: 1; color: Theme.fade(slot.green, 0.35) } } }
                Shape {      // diagonals from the corners, broken before they reach the name, and two short marks
                    visible: !slot.line
                    anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                    ShapePath {
                        strokeWidth: 1; strokeColor: slot.on ? Theme.fade(Theme.teal, 0.16) : Qt.rgba(1, 1, 1, 0.07); fillColor: "transparent"
                        PathSvg {
                            path: {
                                const w = body.width, h = body.height, cx = w / 2, cy = h / 2, m = 22, at = (p, k) => (p[0] + (cx - p[0]) * k).toFixed(1) + " " + (p[1] + (cy - p[1]) * k).toFixed(1);
                                return [[m, m], [w - m, m], [m, h - m], [w - m, h - m]].map(p => "M" + at(p, 0) + " L" + at(p, 0.42) + " M" + at(p, 0.52) + " L" + at(p, 0.6)).join(" ")
                                    + " M" + (cx - 6) + " " + (m - 6) + " h12 M" + (cx - 6) + " " + (h - m + 6) + " h12";
                            }
                        }
                    }
                }
                Rectangle { visible: slot.on; width: 3; height: parent.height; color: Theme.teal }
                Column {
                    visible: !slot.line
                    anchors.centerIn: parent; spacing: 4
                    Text { anchors.horizontalCenter: parent.horizontalCenter; text: slot.modelData[1].toUpperCase(); color: slot.word; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: 1.2 }
                    Text { visible: !slot.strip; anchors.horizontalCenter: parent.horizontalCenter; text: Format.plural(slot.n, qsTr("file"), qsTr("files")).toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.DemiBold; font.letterSpacing: 1 }
                }
                Text { visible: slot.line; x: 14; anchors.verticalCenter: parent.verticalCenter; text: slot.modelData[1].toUpperCase(); color: slot.word; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 1 }
                Text { visible: slot.line; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; text: slot.n; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold }
            }
            Rectangle {
                visible: slot.strip > 0
                anchors.bottom: parent.bottom; width: parent.width; height: slot.strip; color: slot.on ? Theme.mix(Theme.nav, Theme.teal, 0.25) : Theme.mix(Theme.panel, Theme.white, slot.hot ? 0.09 : 0.06)
                Text { anchors.centerIn: parent; text: Format.plural(slot.n, qsTr("file"), qsTr("files")).toUpperCase(); color: slot.on ? slot.word : Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1.2 }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: folders.app.listing.folder = slot.modelData[0] }
        }
    }
}
