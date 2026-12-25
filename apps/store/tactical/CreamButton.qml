import QtQuick
import Nakar.Parts

// Double-framed store button: light cream plate (primary) or dark outlined plate (secondary),
// with optional progress fill from the left.
Item {
    id: btn
    property string text: ""
    property string sub: ""
    property string icon: ""
    property real progress: -1
    property bool dark: false
    signal clicked()
    readonly property bool hot: mouse.containsMouse && enabled
    implicitWidth: Math.max(44, contentCol.implicitWidth + 36)
    implicitHeight: 44
    opacity: enabled || progress >= 0 ? 1 : 0.45

    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.width: 1
        border.color: Theme.creamA(btn.hot ? 0.95 : 0.6)
    }
    Rectangle {
        id: plate
        anchors.fill: parent
        anchors.margins: 4
        color: btn.dark ? (btn.hot ? Theme.lineA(0.12) : Theme.navA(0.6))
                        : (btn.hot ? Theme.white : Theme.cream)
        Behavior on color { ColorAnimation { duration: 120 } }
        clip: true

        Rectangle {
            visible: btn.progress >= 0
            width: parent.width * Math.max(0, Math.min(1, btn.progress))
            height: parent.height
            color: Theme.fade(Theme.teal, btn.dark ? 0.3 : 0.55)
            Behavior on width { NumberAnimation { duration: 220 } }
        }
        Column {
            id: contentCol
            anchors.centerIn: parent
            spacing: 0
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 8
                VIcon {
                    visible: btn.icon !== ""
                    anchors.verticalCenter: parent.verticalCenter
                    name: btn.icon || "mark"
                    size: 15
                    color: btn.dark ? Theme.cream : Theme.nav
                }
                Text {
                    visible: btn.text !== ""
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, Math.max(0, plate.width - (btn.icon ? 40 : 16)))
                    elide: Text.ElideRight
                    text: btn.text
                    color: btn.dark ? Theme.cream : Theme.nav
                    font.family: Theme.ui
                    font.pixelSize: 15
                    font.weight: Font.DemiBold
                    font.letterSpacing: 0.6
                }
            }
            Text {
                visible: btn.sub !== "" && plate.height >= 40
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(implicitWidth, Math.max(0, plate.width - 16))
                elide: Text.ElideRight
                text: btn.sub
                color: btn.dark ? Theme.creamA(0.7) : Theme.fade(Theme.nav, 0.75)
                font.family: Theme.ui
                font.pixelSize: 11
                font.weight: Font.Medium
                font.letterSpacing: 0.5
            }
        }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: if (btn.enabled) btn.clicked()
    }
}
