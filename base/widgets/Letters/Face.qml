import QtQuick
import Quickshell
import Nakar.Parts

Item {
    id: root
    required property var w
    readonly property var c: w.nakar.theme.colors
    readonly property string family: w.nakar.theme.font
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 460, height / 210)))
    readonly property real margin: Math.round(14 * Math.min(1.25, Math.max(0.75, esc)))
    readonly property int total: w.list.length
    readonly property bool fan: w.shape === "fan"
    // Space reserved above and below so letters can rise and tilt without clipping
    readonly property real lift: Math.round(20 * esc)
    readonly property real bottomMargin: fan ? Math.round(16 * esc) : 0
    readonly property real baseH: Math.max(60, height - margin * 2 - upload - bottomMargin)
    readonly property real utilityW: Math.max(80, width - margin * 2 - (fan ? Math.round(16 * esc) : 0))
    readonly property real rowGap: Math.round(10 * esc)
    readonly property real letterW: total > 0
        ? (fan
            ? Math.min(Math.round(baseH * 0.72), Math.max(Math.round(52 * esc), utilityW / Math.max(1, 1 + (total - 1) * 0.96)))
            : Math.min(Math.round(baseH * 0.82), Math.max(Math.round(48 * esc), (utilityW - rowGap * (total - 1)) / total)))
        : 0
    readonly property real stepX: total > 1
        ? (fan
            ? Math.min(letterW * 0.98, (utilityW - letterW) / (total - 1))
            : letterW + rowGap)
        : 0
    readonly property real blockW: total > 0 ? letterW + stepX * (total - 1) : 0
    readonly property real startX: Math.round((width - blockW) / 2)

    Repeater {
        model: root.w.list
        Item {
            id: letter
            required property var modelData
            required property int index
            readonly property bool active: root.w.atop === index
            readonly property real center: (root.total - 1) / 2
            readonly property real delta: index - center
            readonly property real angleBase: root.fan && root.total > 1 ? Math.max(-12, Math.min(12, delta * 4.5)) : 0
            readonly property real arcY: root.fan ? Math.abs(delta) * Math.round(4.5 * root.esc) : 0

            width: root.letterW
            height: root.baseH
            x: root.startX + index * root.stepX
            y: root.margin + root.lift + arcY - (active ? root.lift : 0)
            z: active ? 20 : index + 1
            rotation: active ? 0 : angleBase
            scale: active ? 1.05 : 1

            Behavior on y { enabled: !root.light; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
            Behavior on rotation { enabled: !root.light; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
            Behavior on scale { enabled: !root.light; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

            Rectangle {
                anchors.fill: parent
                radius: Math.min(root.w.nakar.theme.radius, Math.round(18 * root.esc))
                color: letter.active
                    ? Theme.mix(root.c.raised, root.c.accent, root.w.nakar.theme.night ? 0.18 : 0.10)
                    : Theme.fade(root.c.raised, root.light ? 1 : 0.96)
                border {
                    width: letter.active ? 2 : 1
                    color: letter.active ? root.c.accent : Theme.fade(root.c.text, root.w.nakar.theme.night ? 0.16 : 0.13)
                }
                Behavior on color { enabled: !root.light; ColorAnimation { duration: 140 } }
                Behavior on border.color { enabled: !root.light; ColorAnimation { duration: 140 } }

                Column {
                    anchors {
                        left: parent.left; right: parent.right
                        verticalCenter: parent.verticalCenter
                        margins: Math.round(8 * root.esc)
                    }
                    spacing: Math.round(8 * root.esc)

                    Item {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: Math.min(parent.width * 0.72, Math.round(52 * root.esc))
                        height: width

                        Image {
                            id: img
                            anchors.fill: parent
                            source: Quickshell.iconPath(letter.modelData.icon, true)
                            sourceSize: Qt.size(Math.ceil(width * 2), Math.ceil(height * 2))
                            fillMode: Image.PreserveAspectFit
                            smooth: true
                            mipmap: true
                        }
                        VIcon {
                            visible: img.status !== Image.Ready
                            anchors.centerIn: parent
                            name: "app"
                            size: Math.round(parent.width * 0.65)
                            color: root.c.accent
                        }
                    }

                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: letter.modelData.name
                        color: root.c.text
                        elide: Text.ElideRight
                        maximumLineCount: 2
                        wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                        font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: letter.active ? 700 : 600 }
                    }
                }
            }

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onEntered: root.w.focusOn(letter.index)
                onExited: root.w.drop(letter.index)
                onClicked: root.w.open(letter.index)
            }
        }
    }

    Rectangle {
        visible: root.total === 0
        anchors.fill: parent
        radius: root.w.nakar.theme.radius
        color: Theme.fade(root.c.surface, root.light ? 1 : 0.92)
        border { width: 1; color: Theme.fade(root.c.line, 0.8) }
        Text {
            anchors.centerIn: parent
            text: qsTr("No apps to show")
            color: root.c.muted
            font { family: root.family; pixelSize: Math.round(13 * root.esc) }
        }
    }
}
