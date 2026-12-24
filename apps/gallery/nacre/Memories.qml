import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Memories: large cards in a row above the photos.
Column {
    id: strip
    required property var lib
    readonly property var list: lib.memories
    signal opened(var memory)
    visible: list.length > 0
    height: visible ? implicitHeight : 0
    spacing: 0
    SectionHead { width: parent.width; text: qsTr("Memories") }
    ListView {
        width: strip.width; height: Math.max(150, Math.min(230, strip.width * 0.2))
        orientation: ListView.Horizontal; spacing: Theme.gutter; clip: true; boundsBehavior: Flickable.StopAtBounds
        model: strip.list
        delegate: Item {
            id: card
            objectName: "row"
            required property var modelData
            property string thumb: ""
            readonly property var it: modelData.items[0]
            width: height * 1.45; height: ListView.view.height
            Component.onCompleted: strip.lib.ask(it, card)
            Component.onDestruction: strip.lib.drop(it, card)
            RoundImage { anchors.fill: parent; radius: 20; source: card.thumb; pixels: 512; zoom: mouse.containsMouse ? 1.05 : 1 }
            Rectangle { anchors.fill: parent; radius: 20; gradient: Gradient { GradientStop { position: 0.4; color: "transparent" } GradientStop { position: 1; color: Qt.rgba(0, 0.08, 0.1, 0.72) } } }
            Column {
                x: 18; width: parent.width - 36; anchors.bottom: parent.bottom; anchors.bottomMargin: 14
                Say { width: parent.width; title: true; size: 20; color: "#ffffff"; text: card.modelData.title }
                Say { width: parent.width; size: 12.5; color: Qt.rgba(1, 1, 1, 0.85); text: card.modelData.text }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: strip.opened(card.modelData) }
        }
    }
    Item { width: 1; height: 24 }
}
