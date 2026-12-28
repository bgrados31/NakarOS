// The screenshot editor in NakarOS: the bar of every window on top, the picture, and what draws on it below.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".." as Cap

Item {
    id: root
    required property var app
    anchors.fill: parent

    readonly property int rim: Theme.rim
    readonly property bool tight: width < 360
    readonly property bool fits: tools.natural + inks.natural + rim <= width - 2 * rim
    readonly property bool single: fits || height < 420      // both islands in one row; also in a low window, so the picture keeps its room

    // An island as wide as what it carries; if it does not fit, it is dragged sideways
    component Strip: Item {
        id: strip
        default property alias pieces: row.data
        property alias behind: glass.behind
        readonly property real natural: row.implicitWidth + 16
        width: Math.min(natural, root.single && !root.fits ? (root.width - 3 * root.rim) / 2 : root.width - 2 * root.rim); height: 52
        Glass { id: glass; anchors.fill: parent; radius: 26 }
        Flickable {
            anchors { fill: parent; leftMargin: 8; rightMargin: 8 }
            clip: true; contentWidth: row.implicitWidth; contentHeight: height
            flickableDirection: Flickable.HorizontalFlick; boundsBehavior: Flickable.StopAtBounds
            Row { id: row; height: parent.height; spacing: 4 }
        }
    }

    Shell {
        id: shell
        Item {
            x: root.rim; y: Theme.under; width: parent.width - 2 * root.rim; height: Math.max(0, under.y - root.rim - y)
            Cap.CanvasPane { app: root.app; anchors.fill: parent }
        }
        islands: [
            TopBar {
                win: root.app; behind: shell.behind
                showTitle: false
                lead: [
                    Item { width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "camera"; size: 21; color: Theme.accentText } },
                    Say { visible: root.width >= 560; height: 36; verticalAlignment: Text.AlignVCenter; rightPadding: 12; title: true; size: 18; text: qsTr("Screenshot") }
                ]
                tools: [
                    RoundButton { icon: "shot"; label: root.width >= 860 ? qsTr("New", "screenshot") : ""; tip: qsTr("New screenshot (Ctrl+N)"); onClicked: root.app.another() },
                    RoundButton { icon: "type"; label: root.width >= 980 ? qsTr("Copy text") : ""; tip: qsTr("Copy text (Ctrl+T)"); onClicked: root.app.readText() },
                    RoundButton { icon: "copy"; label: root.width >= 760 ? qsTr("Copy") : ""; tip: qsTr("Copy (Ctrl+C)"); onClicked: root.app.copyAndSave() },
                    RoundButton { filled: true; icon: "save"; label: root.width >= 660 ? qsTr("Save") : ""; tip: qsTr("Save (Ctrl+S)"); onClicked: root.app.saveFile() }
                ]
            },
            Item {
                id: under
                width: parent.width; height: root.single ? 52 : 104 + root.rim; y: parent.height - height - root.rim
                Strip {
                    id: tools
                    behind: shell.behind
                    x: root.single ? Math.round((parent.width - width - inks.width - root.rim) / 2) : Math.round((parent.width - width) / 2)
                    Repeater {
                        model: [
                            ["arrow", "arrowLine", qsTr("Arrow (1)")],
                            ["text", "type", qsTr("Text (2)")],
                            ["highlight", "marker", qsTr("Highlight (3)")],
                            ["redact", "", qsTr("Redact (4)")],
                            ["number", "", qsTr("Number (5)")],
                            ["rect", "rect", qsTr("Rectangle (6)")],
                            ["ellipse", "ellipse", qsTr("Ellipse (9)")],
                            ["line", "pencil", qsTr("Freehand (7)")],
                            ["erase", "erase", qsTr("Eraser (0)")],
                            ["crop", "crop", qsTr("Crop (8)")]
                        ]
                        Item {
                            required property var modelData
                            width: 36; height: 36; anchors.verticalCenter: parent.verticalCenter
                            RoundButton {
                                anchors.fill: parent
                                size: 36; soft: true
                                on: root.app.tool === modelData[0]
                                icon: modelData[1]
                                tip: modelData[2]
                                onClicked: root.app.tool = modelData[0]
                            }
                            // Clear filled-block icon for "Redact"
                            Rectangle {
                                visible: modelData[0] === "redact"
                                anchors.centerIn: parent
                                width: 16; height: 12; radius: 2
                                color: root.app.tool === "redact" ? Theme.red : Theme.cream
                            }
                            // Clear "1"-in-circle icon for "Number"
                            Rectangle {
                                visible: modelData[0] === "number"
                                anchors.centerIn: parent
                                width: 18; height: 18; radius: 9
                                color: "transparent"
                                border { width: 1.6; color: root.app.tool === "number" ? Theme.red : Theme.cream }
                                Text {
                                    anchors.centerIn: parent; text: "1"
                                    color: root.app.tool === "number" ? Theme.red : Theme.cream
                                    font { family: Theme.ui; pixelSize: 11; weight: Font.Bold }
                                }
                            }
                        }
                    }
                    Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Theme.lineA(0.18) }
                    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 36; soft: true; icon: "undo"; tip: qsTr("Undo (Ctrl+Z)"); enabled: root.app.past.length > 0 || root.app.cropRect !== null; onClicked: root.app.undo() }
                    RoundButton { anchors.verticalCenter: parent.verticalCenter; size: 36; soft: true; icon: "redo"; tip: qsTr("Redo (Ctrl+Y)"); enabled: root.app.redoStack.length > 0; onClicked: root.app.redo() }
                }
                Strip {
                    id: inks
                    behind: shell.behind
                    x: root.single ? tools.x + tools.width + root.rim : Math.round((parent.width - width) / 2); y: root.single ? 0 : 52 + root.rim
                    Item { width: 2; height: 1 }
                    Repeater {
                        model: root.app.palette
                        Rectangle {
                            required property string modelData
                            width: root.tight ? 20 : 24; height: width; radius: width / 2; anchors.verticalCenter: parent.verticalCenter
                            color: modelData
                            border { width: root.app.activeColor === modelData ? 3 : 1; color: root.app.activeColor === modelData ? Theme.red : Theme.lineA(0.35) }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.app.activeColor = modelData }
                        }
                    }
                    Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Theme.lineA(0.18) }
                    Repeater {
                        model: [2, 4, 8]
                        Rectangle {
                            required property int modelData
                            width: root.tight ? 24 : 28; height: width; radius: width / 2; anchors.verticalCenter: parent.verticalCenter
                            color: root.app.strokeWidth === modelData ? Theme.fade(Theme.red, 0.24) : "transparent"
                            Rectangle { anchors.centerIn: parent; width: modelData + 4; height: modelData + 4; radius: width / 2; color: Theme.cream }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.app.strokeWidth = modelData }
                        }
                    }
                    Segments {
                        visible: root.app.tool === "redact"
                        anchors.verticalCenter: parent.verticalCenter; even: true; pad: 12
                        options: [{ id: "solid", label: qsTr("Solid block") }, { id: "pixelate", label: qsTr("Pixelate") }]
                        current: root.app.redactMode
                        onPicked: id => root.app.redactMode = id
                    }
                    RoundButton {
                        visible: root.app.cropRect !== null
                        anchors.verticalCenter: parent.verticalCenter; size: 32; soft: true; icon: "close"; label: qsTr("Clear crop")
                        onClicked: root.app.clearCrop()
                    }
                    Item { width: 2; height: 1 }
                }
            }
        ]
    }
}
