import QtQuick
import Nakar.Parts
import Nakar.Index

// What the search finds, hanging from its field.
Rectangle {
    id: found
    required property var app
    property real most: 400
    height: Math.min(most, list.contentHeight + 16 + (none.visible ? 44 : 0))
    color: Theme.mix(Theme.panel, "#000000", 0.12); border.width: 1; border.color: Theme.lineA(0.16)
    MouseArea { anchors.fill: parent }
    ListView {
        id: list
        anchors.fill: parent; anchors.margins: 8; clip: true; spacing: 2; boundsBehavior: Flickable.StopAtBounds
        model: found.app.searchResults
        delegate: Item {
            id: hit
            required property var modelData
            required property int index
            readonly property bool on: index === found.app.searchIndex
            width: list.width; height: 50
            Rectangle { anchors.fill: parent; color: hit.on ? Theme.fade(Theme.red, 0.18) : Theme.lineA(mouse.containsMouse ? 0.06 : 0); Rectangle { visible: hit.on; width: 3; height: parent.height; color: Theme.red } }
            VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: Pages.byId(hit.modelData.page).icon; size: 17; color: hit.on ? Theme.red : Theme.creamA(0.8) }
            Column {
                x: 44; width: parent.width - x - 12; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                Text { width: parent.width; elide: Text.ElideRight; text: hit.modelData.title.toUpperCase(); color: hit.on ? Theme.white : Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.8 }
                Text { width: parent.width; elide: Text.ElideRight; text: hit.modelData.desc || ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: found.app.openSearchResult(hit.index) }
        }
    }
    Text { id: none; visible: found.app.searchResults.length === 0; x: 18; width: parent.width - 36; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; text: qsTr("No results for “%1”").arg(found.app.searchText); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13 }
}
