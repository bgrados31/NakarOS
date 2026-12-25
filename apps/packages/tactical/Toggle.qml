import QtQuick
import Nakar.Parts

// Option toggle: rotated teal diamond with compact bold label and optional muted hint.
Item {
    id: tg
    property bool checked: false
    property string text: ""
    property string hint: ""
    signal toggled()
    implicitWidth: box.width + 13 + label.implicitWidth
    implicitHeight: 24
    opacity: enabled ? 1 : 0.4
    Rectangle {
        id: box
        x: 3; anchors.verticalCenter: parent.verticalCenter
        width: 12; height: 12; rotation: 45
        color: tg.checked ? Theme.teal : "transparent"
        border.width: 1.5; border.color: tg.checked ? Theme.teal : Theme.creamA(0.5)
        Behavior on color { ColorAnimation { duration: 120 } }
    }
    Text {
        id: label
        anchors.left: box.right; anchors.leftMargin: 10; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
        elide: Text.ElideRight
        textFormat: tg.hint ? Text.StyledText : Text.PlainText
        text: tg.text + (tg.hint ? ' <font color="' + Theme.muted + '">' + tg.hint + '</font>' : "")
        color: mouse.containsMouse && tg.enabled ? Theme.white : Theme.creamA(0.85)
        font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true
        cursorShape: tg.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: if (tg.enabled) tg.toggled()
    }
}
