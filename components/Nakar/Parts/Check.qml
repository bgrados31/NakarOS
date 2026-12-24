import QtQuick

// Checkbox with its label (or alone): a diamond in angular themes and a square in the others.
Item {
    id: check
    property string text: ""
    property string hint: ""             // a quieter clarification
    property bool checked: false
    property color tint: Theme.red
    signal toggled()
    implicitWidth: box.width + 8 + (text ? label.implicitWidth + 8 : 0); implicitHeight: 24
    opacity: enabled ? 1 : 0.5
    Rectangle {
        id: box
        x: 3; anchors.verticalCenter: parent.verticalCenter
        width: Theme.angular ? 13 : 16; height: width; rotation: Theme.angular ? 45 : 0; radius: Theme.angular ? 0 : 4
        color: check.checked ? check.tint : "transparent"
        border.width: 1.5; border.color: check.checked ? check.tint : Theme.creamA(mouse.containsMouse ? 0.9 : 0.45)
        VIcon { visible: check.checked && !Theme.angular; anchors.centerIn: parent; name: "check"; size: 11; color: Theme.redText }
    }
    Text {
        id: label
        visible: check.text !== ""
        anchors.left: box.right; anchors.leftMargin: 11; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
        textFormat: check.hint ? Text.StyledText : Text.PlainText
        text: check.text + (check.hint ? "&nbsp; <font color=\"" + Theme.muted + "\">" + check.hint + "</font>" : ""); elide: Text.ElideRight; color: Theme.creamA(0.88); font.family: Theme.ui; font.pixelSize: 13
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: check.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: check.toggled() }
}
