import QtQuick

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    Rectangle { anchors { fill: parent; bottomMargin: 8 } color: root.c.surface; opacity: 0.94 }
    Text {
        x: 24; anchors { verticalCenter: parent.verticalCenter; verticalCenterOffset: -4 }
        text: Qt.formatDateTime(root.nakar.clock.date, "HH:mm")
        color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 24; bold: true }
    }
    // The center button with cut corners.
    Canvas {
        id: play
        width: 230; height: 56; anchors.horizontalCenter: parent.horizontalCenter
        property color fill: area.containsMouse ? Qt.lighter(root.c.accent, 1.12) : root.c.accent
        onFillChanged: requestPaint()
        onPaint: {
            const g = getContext("2d"); g.reset(); g.fillStyle = fill
            g.moveTo(0, 0); g.lineTo(width, 0); g.lineTo(width - 24, height); g.lineTo(24, height); g.closePath(); g.fill()
        }
        Text { anchors.centerIn: parent; text: "APPS"; color: root.c.onAccent; font { family: root.nakar.theme.font; pixelSize: 26; bold: true; letterSpacing: 3 } }
        MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: root.nakar.toggleLauncher() }
    }
}
