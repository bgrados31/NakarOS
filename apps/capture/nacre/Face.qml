// Nacre face of the screenshot annotation editor. Single margin (rim) for top bar, canvas, and bottom bar.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".." as Cap

Item {
    id: root
    required property var app
    anchors.fill: parent

    readonly property int rim: Theme.rim

    // Soft Nacre background
    Rectangle { anchors.fill: parent; color: Theme.nav }

    // ── top bar with tools and actions ──
    Glass {
        id: topBar
        objectName: "wide"
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: root.rim; rightMargin: root.rim; topMargin: root.rim }
        height: 52; radius: 26

        Flickable {
            id: toolStrip
            anchors { left: parent.left; leftMargin: 8; right: rightActions.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            height: 36; clip: true
            contentWidth: toolRow.implicitWidth; contentHeight: 36
            flickableDirection: Flickable.HorizontalFlick
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: toolRow
                height: 36; spacing: 4
                Repeater {
                    model: [
                        ["arrow", "arrowLine", qsTr("Arrow (1)")],
                        ["text", "type", qsTr("Text (2)")],
                        ["highlight", "marker", qsTr("Highlight (3)")],
                        ["redact", "", qsTr("Redact (4)")],
                        ["number", "", qsTr("Number (5)")],
                        ["rect", "rect", qsTr("Rectangle (6)")],
                        ["line", "pencil", qsTr("Freehand (7)")],
                        ["crop", "crop", qsTr("Crop (8)")]
                    ]
                    Item {
                        required property var modelData
                        width: 36; height: 36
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
                Item { width: 4; height: 1 }
                Rectangle { width: 1; height: 24; anchors.verticalCenter: parent.verticalCenter; color: Theme.lineA(0.18) }
                Item { width: 4; height: 1 }
                RoundButton { size: 36; soft: true; icon: "undo"; tip: qsTr("Undo (Ctrl+Z)"); enabled: root.app.ops.length > 0 || root.app.cropRect !== null; onClicked: root.app.undo() }
                RoundButton { size: 36; soft: true; icon: "redo"; tip: qsTr("Redo (Ctrl+Y)"); enabled: root.app.redoStack.length > 0; onClicked: root.app.redo() }
            }
        }

        Row {
            id: rightActions
            anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
            spacing: 8
            RoundButton { size: 36; soft: true; icon: "copy"; label: root.width >= 760 ? qsTr("Copy") : ""; tip: qsTr("Copy (Ctrl+C)"); onClicked: root.app.copyAndSave() }
            RoundButton { size: 36; filled: true; icon: "save"; label: root.width >= 660 ? qsTr("Save") : ""; tip: qsTr("Save (Ctrl+S)"); onClicked: root.app.saveFile() }
        }
    }

    // ── central canvas panel (aligned to the same margin as the bars) ──
    Glass {
        id: canvasFrame
        objectName: "wide"
        anchors {
            left: parent.left; right: parent.right
            top: topBar.bottom; bottom: bottomBar.top
            leftMargin: root.rim; rightMargin: root.rim
            topMargin: root.rim; bottomMargin: root.rim
        }
        radius: 20

        Cap.CanvasPane {
            app: root.app
            anchors { fill: parent; margins: root.height < 360 ? 4 : 8 }
        }
    }

    // ── bottom bar: colors, stroke width, redaction mode, and crop status ──
    Glass {
        id: bottomBar
        objectName: "wide"
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: root.rim; rightMargin: root.rim; bottomMargin: root.rim }
        height: 48; radius: 24

        Flickable {
            anchors { fill: parent; leftMargin: root.width < 360 ? 8 : 12; rightMargin: root.width < 360 ? 8 : 12 }
            clip: true
            contentWidth: Math.max(width, botRow.implicitWidth)
            contentHeight: height
            flickableDirection: Flickable.HorizontalFlick
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: botRow
                anchors.centerIn: parent
                spacing: root.width < 360 ? 4 : 8

                Repeater {
                    model: root.app.palette
                    Rectangle {
                        required property string modelData
                        width: root.width < 360 ? 20 : 24; height: width; radius: width / 2; anchors.verticalCenter: parent.verticalCenter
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
                        width: root.width < 360 ? 24 : 28; height: width; radius: width / 2; anchors.verticalCenter: parent.verticalCenter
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
                    size: 32; soft: true; icon: "close"; label: qsTr("Clear crop")
                    onClicked: root.app.clearCrop()
                }
            }
        }
    }
}
