import QtQuick
import Nakar.Parts
import Nakar.Nako

Item {
    id: root
    required property var w
    readonly property var nakar: w.nakar
    readonly property bool light: nakar.quality === "light"
    // The water only moves on hover: idle, it costs nothing
    Beach { id: beach; anchors.fill: parent; nakar: root.nakar; radius: Math.min(root.nakar.theme.radius, height / 2); crab: root.w.alive; lively: atop.hovered && !root.light }
    HoverHandler { id: atop }
    Rectangle {
        anchors { right: parent.right; top: parent.top; margins: 10 }
        width: 34; height: 34; radius: 17; color: "#a0ffffff"; opacity: atop.hovered ? 1 : 0; visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 140 } }
        VIcon { anchors.centerIn: parent; name: "brush"; size: 18; color: "#1d3a44" }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.w.open() }
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Decorate")
    }
}
