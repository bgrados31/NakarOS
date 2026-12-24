import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// An app you already have: who it is, one line below, and at the bottom a detail and what you can do with it.
Item {
    id: card
    required property var app
    property var item: ({})
    property string detail: ""
    property string value: ""
    property real level: -2              // when work is in progress, how far along it is
    property bool opens: true
    default property alias tools: extra.data
    height: 124
    Slab { anchors.fill: parent; hot: mouse.containsMouse }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; enabled: card.opens; cursorShape: Qt.PointingHandCursor; onClicked: card.app.openApp(card.item) }
    AppArt { id: art; x: 16; y: 16; width: 48; height: 48; radius: 13; app: card.app; sourceUrl: card.item.icon || ""; fallbackText: card.item.name || "?" }
    Column {
        anchors.left: art.right; anchors.leftMargin: 14; anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: art.verticalCenter; spacing: 2
        Say { width: parent.width; size: 15; strong: 660; text: card.item.name || "" }
        Say { visible: text !== ""; width: parent.width; quiet: true; size: 13; text: card.detail }
    }
    Say { anchors.left: parent.left; anchors.leftMargin: 16; anchors.right: extra.left; anchors.rightMargin: 12; anchors.verticalCenter: extra.verticalCenter; quiet: true; size: 13; text: card.value }
    Row { id: extra; anchors.right: parent.right; anchors.rightMargin: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 10; height: 36; spacing: 6 }
    Fill { visible: card.level > -2; anchors.bottom: parent.bottom; x: 20; width: parent.width - 40; level: card.level }
}
