import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// A list row: the app, one line below, a detail on the right, and its buttons. Side actions never shift.
Item {
    id: row
    required property var app
    property var item: ({})
    property string detail: ""
    property string value: ""            // detail on the right, when it fits
    property real valueW: 110
    property real level: -2              // when work is in progress, how far along it is
    property bool opens: true
    property bool inside: false          // inside a Section, which already provides margin; three of these match four settings rows
    default property alias tools: extra.data
    readonly property bool roomy: width >= 620 && value !== ""
    width: parent ? parent.width : 0; height: inside ? 64 : 60
    Rectangle { anchors.fill: parent; anchors.leftMargin: row.inside ? 0 : 8; anchors.rightMargin: row.inside ? 0 : 8; radius: 14; color: Theme.creamA(mouse.containsMouse ? 0.05 : 0) }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; enabled: row.opens; cursorShape: Qt.PointingHandCursor; onClicked: row.app.openApp(row.item) }
    AppArt { id: art; x: row.inside ? 10 : 16; anchors.verticalCenter: parent.verticalCenter; width: 40; height: 40; radius: 11; app: row.app; sourceUrl: row.item.icon || ""; fallbackText: row.item.name || "?" }
    Column {
        anchors.left: art.right; anchors.leftMargin: 12; anchors.right: fact.visible ? fact.left : extra.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 1
        Say { width: parent.width; size: 14.5; strong: 640; text: row.item.name || "" }
        Say { visible: text !== ""; width: parent.width; quiet: true; size: 12.5; text: row.detail }
    }
    Say { id: fact; visible: row.roomy; anchors.right: extra.left; anchors.rightMargin: 12; width: row.valueW; horizontalAlignment: Text.AlignRight; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13; text: row.value }
    Row { id: extra; anchors.right: parent.right; anchors.rightMargin: row.inside ? 10 : 16; anchors.verticalCenter: parent.verticalCenter; spacing: 4 }
    Fill { visible: row.level > -2; anchors.bottom: parent.bottom; anchors.bottomMargin: 2; x: 68; width: parent.width - x - 16; level: row.level }
}
