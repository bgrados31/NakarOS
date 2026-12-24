import QtQuick

// The primary button on a page, light on dark: icon and action, with an optional line below.
Item {
    id: box
    property string text: ""
    property string label: ""
    property string icon: "mark"
    property bool ringed: true           // the icon inside a ring
    property real iconSize: 15
    property real tracking: 0
    readonly property real contentWidth: row.implicitWidth
    readonly property bool hot: mouse.containsMouse && enabled
    signal clicked()
    implicitWidth: contentWidth + 50; implicitHeight: 50
    opacity: enabled ? 1 : 0.45

    Rectangle { anchors.fill: parent; color: "transparent"; radius: Theme.radius; border.width: 1; border.color: Theme.creamA(box.hot ? 0.95 : 0.65) }
    Rectangle {
        anchors.fill: parent; anchors.margins: 4; radius: Math.max(0, Theme.radius - 3)
        color: box.hot ? Theme.white : Theme.cream
        Behavior on color { ColorAnimation { duration: 120 } }
        Column {
            anchors.centerIn: parent
            Row {
                id: row
                anchors.horizontalCenter: parent.horizontalCenter; spacing: 7
                RingIcon { visible: box.ringed; size: box.iconSize; name: box.icon; tint: Theme.nav; anchors.verticalCenter: parent.verticalCenter }
                VIcon { visible: !box.ringed; size: box.iconSize; name: box.icon; color: Theme.nav; anchors.verticalCenter: parent.verticalCenter }
                Text { visible: box.text !== ""; text: box.text; color: Theme.nav; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: box.tracking }
            }
            Text {
                visible: box.label !== ""
                anchors.horizontalCenter: parent.horizontalCenter
                text: box.label; color: Theme.nav; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Medium; font.letterSpacing: 0.5
            }
        }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: box.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: box.clicked() }
}
