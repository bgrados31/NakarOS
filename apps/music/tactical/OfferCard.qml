import QtQuick
import Nakar.Parts
import ".."

// A list, an album, an artist, a station or a song as an offer: its cover, its name and what it is. Under the pointer it rises and shows its play.
Item {
    id: card
    required property var app
    required property var item
    property bool playable: true
    signal picked()
    signal playPicked()
    readonly property string kind: item.kind || ""
    readonly property bool round: kind === "artist"
    readonly property bool hot: mouse.containsMouse || play.containsMouse || activeFocus
    readonly property string chip: ({ playlist: qsTr("List", "music kind"), mix: qsTr("Mix", "daily mix"), album: qsTr("Album"), artist: qsTr("Artist"), radio: qsTr("Radio", "singular"), podcast: qsTr("Podcast"), episode: qsTr("Episode") })[kind] || qsTr("Song", "kind")
    width: 176; height: width + 60
    activeFocusOnTab: true
    Accessible.role: Accessible.Button; Accessible.name: item.title || item.name || ""
    Keys.onReturnPressed: picked()
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | (card.item.uri && !card.playable ? Qt.RightButton : 0); onClicked: card.picked() }
    Rectangle {
        width: parent.width; height: parent.height; y: card.hot ? -4 : 0
        color: card.hot ? Theme.tile : Theme.panel; border.width: 1; border.color: Theme.creamA(card.hot ? 0.55 : 0.1)
        Behavior on y { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
        CoverArt {
            id: art
            x: 10; y: 10; width: parent.width - 20; height: width
            app: card.app; pixels: 360; radius: card.round ? width / 2 : 0
            cover: card.item.cover || ""; seed: card.item.title || card.item.name || ""
            icon: card.round ? "person" : card.kind === "radio" ? "wifi" : card.kind === "podcast" || card.kind === "episode" ? "mic" : "music"
        }
        Item {
            visible: card.playable && !card.round && card.hot
            anchors.right: art.right; anchors.bottom: art.bottom; anchors.margins: 8; width: 40; height: 40
            Rectangle { anchors.centerIn: parent; width: 30; height: 30; rotation: 45; color: play.containsMouse ? Qt.lighter(Theme.red, 1.12) : Theme.red }
            VIcon { anchors.centerIn: parent; name: "play"; size: 13; color: Theme.redText }
            MouseArea { id: play; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: card.playPicked() }
        }
        Words { x: 12; y: parent.width + 6; width: parent.width - 24; big: true; text: (card.item.title || card.item.name || "").toUpperCase(); font.pixelSize: 22 }
        Rectangle {
            id: tag
            x: 12; y: parent.width + 33; width: what.implicitWidth + 12; height: 18; color: Theme.lineA(0.08)
            Words { id: what; anchors.centerIn: parent; text: card.chip.toUpperCase(); color: Theme.muted; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1 }
        }
        Words { x: tag.x + tag.width + 8; anchors.verticalCenter: tag.verticalCenter; width: parent.width - x - 10; text: card.item.subtitle || card.item.artist || (card.item.count ? Format.plural(card.item.count, qsTr("song"), qsTr("songs")) : ""); color: Theme.muted; font.pixelSize: 11 }
    }
}
