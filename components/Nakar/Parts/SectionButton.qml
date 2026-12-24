import QtQuick

// Wide section button: its name over a faint crop of its newest image. `strong`: light.
Item {
    id: sec
    property string text: ""
    property url picture
    property bool strong: false
    signal clicked()
    height: 40
    opacity: enabled ? 1 : 0.4
    readonly property bool hot: mouse.containsMouse && enabled
    Rectangle { anchors.fill: parent; radius: Theme.radius; color: sec.strong ? (sec.hot ? Theme.white : Theme.cream) : Theme.section }
    Image {
        anchors.fill: parent; anchors.margins: 1
        source: sec.picture; sourceSize.width: 400
        fillMode: Image.PreserveAspectCrop; asynchronous: true
        opacity: sec.hot ? 0.4 : 0.22
        Behavior on opacity { NumberAnimation { duration: 150 } }
    }
    Rectangle { anchors.fill: parent; radius: Theme.radius; color: "transparent"; border.width: 1; border.color: sec.hot ? Theme.creamA(0.7) : Theme.lineA(0.16) }
    Text {
        anchors.centerIn: parent
        width: Math.min(implicitWidth, parent.width - 16); elide: Text.ElideRight
        text: sec.text; color: sec.strong ? Theme.nav : Theme.cream
        font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: 0.5
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: sec.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: sec.clicked() }
}
