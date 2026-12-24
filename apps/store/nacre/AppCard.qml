import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// An app: what it is and, on the right, what you can do with it. Fills up while installing.
Item {
    id: card
    required property var app
    required property var item
    property bool plain: false
    readonly property var act: app.actionState(item)
    readonly property bool busy: act.kind === "busy"
    height: 104
    Slab { anchors.fill: parent; hot: mouse.containsMouse }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: card.app.openApp(card.item) }
    AppArt { id: art; x: 16; anchors.verticalCenter: parent.verticalCenter; width: 56; height: 56; radius: 14; app: card.app; sourceUrl: card.item.icon || ""; fallbackText: card.item.name || "?" }
    Column {
        anchors.left: art.right; anchors.leftMargin: 16; anchors.right: go.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 3
        Row {
            width: parent.width; spacing: 6
            Say { width: Math.min(implicitWidth, parent.width - (sure.visible ? 22 : 0)); size: 15; strong: 660; text: card.item.name || "" }
            VIcon { id: sure; visible: !!card.item.verified; anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 15; color: Theme.teal }
        }
        Say { width: parent.width; quiet: true; size: 13; wrapMode: Text.Wrap; maximumLineCount: 2; lineHeight: 1.1; text: (!card.plain && card.item.equivalenceNote) || card.item.summary || "" }
        Say { visible: text !== ""; width: parent.width; size: 12; strong: 620; color: card.item.insecure ? Theme.danger : Theme.gold; text: card.item.insecure ? qsTr("Known security issues") : card.item.notFree ? qsTr("Proprietary") : "" }
    }
    RoundButton {
        id: go
        anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter
        soft: true; on: card.act.kind === "update"; enabled: !!card.act.can
        icon: card.busy ? "clock" : card.act.icon || "download"; tip: card.act.label
        onClicked: card.app.primaryAction(card.item)
    }
    Fill { visible: card.busy; anchors.bottom: parent.bottom; x: 20; width: parent.width - 40; level: card.act.progress }
}
