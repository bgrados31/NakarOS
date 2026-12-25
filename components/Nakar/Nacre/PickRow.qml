import QtQuick
import Nakar.Parts

// A setting with several choices: its name and, on the right, the selected one. Clicking opens a menu with the rest.
Item {
    id: row
    property string text: ""
    property string value: ""
    property string icon: ""
    signal opened(Item from)
    width: parent ? parent.width : 0; implicitHeight: 48
    opacity: enabled ? 1 : 0.4
    Accessible.role: Accessible.ComboBox; Accessible.name: text + ": " + value
    Rectangle { anchors.fill: parent; radius: Theme.r(12); color: Theme.creamA(mouse.containsMouse && row.enabled ? 0.05 : 0) }
    Rectangle { visible: Theme.angular; x: Math.max(name.x + name.width, Math.min(worth.x + worth.width - worth.contentWidth, parent.width - 160)) - 12; width: parent.width - x - 10; y: 8; height: parent.height - 16; color: Theme.tile; border { width: 1; color: Theme.creamA(mouse.containsMouse ? 0.3 : 0.12) } }
    VIcon { id: sign; visible: row.icon !== ""; x: 10; anchors.verticalCenter: parent.verticalCenter; name: row.icon || "file"; size: 17; color: Theme.muted }
    Say { id: name; x: sign.visible ? 36 : 10; anchors.verticalCenter: parent.verticalCenter; size: 13.5; strong: 580; text: row.text }
    Say { id: worth; anchors.left: name.right; anchors.leftMargin: 12; anchors.right: chev.left; anchors.rightMargin: 5; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; elide: Text.ElideMiddle; size: 13.5; color: Theme.angular ? Theme.white : Theme.accentText; strong: 600; text: row.value }
    VIcon { id: chev; anchors.right: parent.right; anchors.rightMargin: Theme.angular ? 20 : 10; anchors.verticalCenter: parent.verticalCenter; name: "chev"; size: 14; color: Theme.muted }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: row.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: row.opened(row) }
}
