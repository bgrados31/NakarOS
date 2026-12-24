import QtQuick

// Small clickable text: a sort option, a filter, "ADJUST".
Text {
    id: link
    property bool on: false
    property real reach: 6               // how far the clickable area extends
    readonly property bool hovered: mouse.containsMouse
    signal clicked()
    color: hovered && enabled ? Theme.white : on ? Theme.gold : Theme.creamA(0.6)
    font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1
    MouseArea {
        id: mouse
        anchors.fill: parent; anchors.margins: -link.reach; hoverEnabled: true
        cursorShape: link.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: link.clicked()
    }
}
