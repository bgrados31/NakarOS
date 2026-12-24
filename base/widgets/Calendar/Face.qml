import QtQuick
import Nakar.Parts
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 280, height / 280)))
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    Item {
        id: bbox
        anchors.fill: parent
        readonly property real tallCab: Math.round(32 * root.esc)
        readonly property real weekTall: Math.round(22 * root.esc)
        readonly property real gapAnd: Math.round(6 * root.esc)
        readonly property real gridTall: Math.max(40, height - tallCab - weekTall - gapAnd * 2)
        readonly property real colW: width / 7
        readonly property real rowH: gridTall / root.w.rows

        // Header: month and navigation buttons
        Item {
            id: cab
            width: parent.width; height: bbox.tallCab

            Item {
                id: zoneTit
                anchors { left: parent.left; right: arrows.left; rightMargin: Math.round(8 * root.esc); top: parent.top; bottom: parent.bottom }
                Text {
                    id: titMonth
                    anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                    width: Math.max(20, zoneTit.width - (todayDot.visible ? todayDot.width + Math.round(6 * root.esc) : 0))
                    text: root.w.title
                    color: root.c.text
                    elide: Text.ElideRight
                    font { family: root.family; pixelSize: Math.round(15 * root.esc); weight: 700 }
                }
                Rectangle {
                    id: todayDot
                    visible: root.w.jump !== 0
                    x: Math.min(titMonth.paintedWidth, titMonth.width) + Math.round(6 * root.esc)
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.round(6 * root.esc); height: width; radius: width / 2
                    color: root.c.accent
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: root.w.jump !== 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: root.w.goToToday()
                }
            }

            Row {
                id: arrows
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                spacing: Math.round(4 * root.esc)
                Repeater {
                    model: [{ic: "back", fn: () => root.w.previous()}, {ic: "forward", fn: () => root.w.next()}]
                    Rectangle {
                        id: btn
                        required property var modelData
                        width: Math.round(28 * root.esc); height: width; radius: width / 2
                        color: ma.containsMouse ? Theme.fade(root.c.text, 0.12) : "transparent"
                        Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }
                        VIcon {
                            anchors.centerIn: parent
                            name: btn.modelData.ic
                            size: Math.round(15 * root.esc)
                            color: root.c.text
                        }
                        MouseArea {
                            id: ma
                            anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                            onClicked: btn.modelData.fn()
                        }
                    }
                }
            }
        }

        // Days of the week
        Row {
            id: week
            y: bbox.tallCab + bbox.gapAnd
            width: parent.width; height: bbox.weekTall
            Repeater {
                model: root.w.headings
                Text {
                    required property string modelData
                    width: bbox.colW; height: parent.height
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: modelData
                    color: root.c.muted
                    font { family: root.family; pixelSize: Math.round(11 * root.esc); weight: 650 }
                }
            }
        }

        // Day grid
        Grid {
            y: week.y + week.height + bbox.gapAnd
            width: parent.width; height: bbox.gridTall
            columns: 7
            Repeater {
                model: root.w.cells
                Item {
                    id: day
                    required property var modelData
                    width: bbox.colW; height: bbox.rowH
                    readonly property real mark: Math.min(width - 2, height - 2, Math.round(30 * root.esc))
                    Rectangle {
                        visible: day.modelData.es
                        anchors.centerIn: parent
                        width: day.mark; height: day.mark; radius: width / 2
                        color: root.c.accent
                    }
                    Text {
                        anchors.centerIn: parent
                        visible: day.modelData.valid
                        text: day.modelData.n
                        color: day.modelData.es ? root.c.onAccent : root.c.text
                        opacity: day.modelData.es ? 1 : day.modelData.finde ? 0.55 : 0.95
                        font { family: root.family; pixelSize: Math.round(13 * root.esc); weight: day.modelData.es ? 700 : 500 }
                    }
                }
            }
            WheelHandler { onWheel: e => e.angleDelta.y > 0 ? root.w.previous() : root.w.next() }
        }
    }
}
