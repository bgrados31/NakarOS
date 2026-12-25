import QtQuick
import Nakar.Parts

// A tool of the player's right corner: its picture over its word. Without `icon`, the four corners.
Item {
    id: tab
    property string icon: ""
    property string text: ""
    property string tip: ""
    property bool on: false
    signal clicked()
    readonly property color ink: on ? Theme.teal : mouse.containsMouse ? Theme.white : Theme.cream
    width: 48; height: 46
    Accessible.role: Accessible.Button; Accessible.name: tip || text
    Rectangle {
        anchors.fill: parent; anchors.margins: -2; color: Theme.lineA(mouse.pressed ? 0.16 : 0.08); border.width: 1; border.color: Theme.lineA(0.14)
        opacity: mouse.containsMouse ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 120 } }
    }
    VIcon { visible: tab.icon !== ""; anchors.horizontalCenter: parent.horizontalCenter; y: 4; name: tab.icon || "mark"; size: 20; color: tab.ink }
    CornerMark { visible: tab.icon === ""; anchors.horizontalCenter: parent.horizontalCenter; y: 5; color: tab.ink }
    Words { anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; text: tab.text.toUpperCase(); color: tab.on || mouse.containsMouse ? tab.ink : Theme.muted; font.family: Theme.cond; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 0.4 }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tab.clicked() }
    Tip { shown: mouse.containsMouse; text: tab.tip; side: "above" }
}
