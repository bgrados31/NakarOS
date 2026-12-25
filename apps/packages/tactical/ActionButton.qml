import QtQuick
import Nakar.Parts

// Flat rectangular button: cream when primary, outlined otherwise, red-tinted when danger.
Rectangle {
    id: btn
    property string text: ""
    property bool primary: false
    property bool danger: false
    signal clicked()
    implicitWidth: label.implicitWidth + 36
    implicitHeight: 34
    opacity: enabled ? 1 : 0.4
    color: primary ? (mouse.containsMouse && enabled ? Theme.white : Theme.cream)
                   : (mouse.containsMouse && enabled ? Qt.rgba(1, 1, 1, 0.12) : "transparent")
    border.width: primary ? 0 : 1
    border.color: danger ? Theme.fade(Theme.red, 0.6) : Theme.creamA(0.4)
    Behavior on color { ColorAnimation { duration: 120 } }
    Text {
        id: label
        anchors.centerIn: parent
        width: Math.min(implicitWidth, btn.width - 10); elide: Text.ElideRight
        text: btn.text
        color: btn.primary ? Theme.nav : btn.danger ? Theme.mix(Theme.red, Theme.white, 0.25) : Theme.cream
        font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true
        cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: if (btn.enabled) btn.clicked()
    }
}
