// Tactical face (angular themes) of the screenshot annotation editor. Single margin (rim) across the full width.
import QtQuick
import Nakar.Parts
import ".." as Cap

Item {
    id: root
    required property var app
    anchors.fill: parent

    readonly property int rim: root.width < 620 ? 10 : 16

    Rectangle { anchors.fill: parent; color: Theme.nav }

    Rectangle {
        id: topBar
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 48
        color: Theme.panel
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: Theme.edge }

        Flickable {
            anchors { left: parent.left; leftMargin: root.rim; right: rightActions.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            height: 36; clip: true
            contentWidth: toolRow.implicitWidth; contentHeight: 36
            flickableDirection: Flickable.HorizontalFlick
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: toolRow
                height: 36; spacing: 4
                Repeater {
                    model: [
                        ["arrow", "arrowLine", qsTr("Arrow (1)").toUpperCase()],
                        ["text", "type", qsTr("Text (2)").toUpperCase()],
                        ["highlight", "marker", qsTr("Highlight (3)").toUpperCase()],
                        ["redact", "eye", qsTr("Redact (4)").toUpperCase()],
                        ["number", "plus", qsTr("Number (5)").toUpperCase()],
                        ["rect", "rect", qsTr("Rectangle (6)").toUpperCase()],
                        ["ellipse", "ellipse", qsTr("Ellipse (9)").toUpperCase()],
                        ["line", "pencil", qsTr("Freehand (7)").toUpperCase()],
                        ["erase", "erase", qsTr("Eraser (0)").toUpperCase()],
                        ["crop", "crop", qsTr("Crop (8)").toUpperCase()]
                    ]
                    BarButton {
                        required property var modelData
                        anchors.verticalCenter: parent.verticalCenter
                        icon: modelData[1]
                        tip: modelData[2]
                        on: root.app.tool === modelData[0]
                        onActivated: root.app.tool = modelData[0]
                    }
                }
                BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "undo"; tip: qsTr("Undo").toUpperCase(); enabled: root.app.past.length > 0 || root.app.cropRect !== null; onActivated: root.app.undo() }
                BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "redo"; tip: qsTr("Redo").toUpperCase(); enabled: root.app.redoStack.length > 0; onActivated: root.app.redo() }
            }
        }

        Row {
            id: rightActions
            anchors { right: parent.right; rightMargin: root.rim; verticalCenter: parent.verticalCenter }
            spacing: 8
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "shot"; tip: qsTr("New screenshot (Ctrl+N)").toUpperCase(); onActivated: root.app.another() }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "type"; tip: qsTr("Copy text (Ctrl+T)").toUpperCase(); onActivated: root.app.readText() }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "copy"; label: root.width >= 760 ? qsTr("Copy").toUpperCase() : ""; tip: qsTr("Copy (Ctrl+C)").toUpperCase(); onActivated: root.app.copyAndSave() }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "save"; label: root.width >= 660 ? qsTr("Save").toUpperCase() : ""; tip: qsTr("Save (Ctrl+S)").toUpperCase(); accent: true; onActivated: root.app.saveFile() }
            WindowButtons { anchors.verticalCenter: parent.verticalCenter; win: root.app; room: root.width; onCloseClicked: root.app.quit() }
        }
    }

    Rectangle {
        id: canvasFrame
        anchors {
            left: parent.left; right: parent.right
            top: topBar.bottom; bottom: botBar.top
            leftMargin: root.rim; rightMargin: root.rim
            topMargin: root.rim; bottomMargin: root.rim
        }
        color: Theme.panel
        border { width: 1; color: Theme.edge }

        Cap.CanvasPane {
            app: root.app
            anchors { fill: parent; margins: root.height < 360 ? 4 : 8 }
        }
    }

    Rectangle {
        id: botBar
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 44
        color: Theme.panel
        Rectangle { anchors { left: parent.left; right: parent.right; top: parent.top } height: 1; color: Theme.edge }

        Flickable {
            anchors { fill: parent; leftMargin: root.rim; rightMargin: root.rim }
            clip: true
            contentWidth: Math.max(width, botRow.implicitWidth)
            contentHeight: height
            flickableDirection: Flickable.HorizontalFlick
            boundsBehavior: Flickable.StopAtBounds

            Row {
                id: botRow
                anchors.centerIn: parent; spacing: root.width < 360 ? 4 : 8
                Repeater {
                    model: root.app.palette
                    Rectangle {
                        required property string modelData
                        width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter
                        color: modelData
                        border { width: root.app.activeColor === modelData ? 2 : 1; color: root.app.activeColor === modelData ? Theme.red : Theme.edge }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.app.activeColor = modelData }
                    }
                }
                Rectangle { width: 1; height: 20; anchors.verticalCenter: parent.verticalCenter; color: Theme.edge }
                Repeater {
                    model: [2, 4, 8]
                    Rectangle {
                        required property int modelData
                        width: root.width < 360 ? 24 : 28; height: width; anchors.verticalCenter: parent.verticalCenter
                        color: root.app.strokeWidth === modelData ? Theme.tile : "transparent"
                        border { width: 1; color: root.app.strokeWidth === modelData ? Theme.red : Theme.edge }
                        Rectangle { anchors.centerIn: parent; width: modelData + 4; height: modelData + 4; color: Theme.cream }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.app.strokeWidth = modelData }
                    }
                }
                BarButton {
                    visible: root.app.tool === "redact"
                    anchors.verticalCenter: parent.verticalCenter
                    label: root.app.redactMode === "solid" ? qsTr("Solid block").toUpperCase() : qsTr("Pixelate").toUpperCase()
                    onActivated: root.app.redactMode = root.app.redactMode === "solid" ? "pixelate" : "solid"
                }
                BarButton {
                    visible: root.app.cropRect !== null
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "close"; label: qsTr("Clear crop").toUpperCase()
                    onActivated: root.app.clearCrop()
                }
            }
        }
    }
}
