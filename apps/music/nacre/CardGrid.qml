import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../tactical" as Tactical

// Aligned grid of square cards (mixes, albums, artists, playlists, podcasts, or radios).
Item {
    id: grid
    required property var app
    property var items: []
    property real want: 176
    property int least: 2
    property bool fixedCount: false
    signal picked(var item, int index)
    signal playPicked(var item, int index)

    readonly property Columns cols: Columns {
        width: grid.width
        want: grid.want
        least: grid.least
        count: grid.fixedCount ? (grid.items || []).length : 0
    }
    readonly property int cardHeight: cols.w + (Theme.angular ? 60 : 42)

    width: parent ? parent.width : 600
    height: cols.tall((items || []).length, cardHeight)

    // angular themes: as offers
    Repeater {
        model: Theme.angular ? grid.items || [] : []
        Tactical.OfferCard {
            required property var modelData
            required property int index
            app: grid.app; item: modelData; width: grid.cols.w; x: grid.cols.cellX(index); y: grid.cols.cellY(index, grid.cardHeight)
            onPicked: grid.picked(modelData, index); onPlayPicked: grid.playPicked(modelData, index)
        }
    }
    Repeater {
        model: Theme.angular ? [] : grid.items || []
        Item {
            id: card
            required property var modelData
            required property int index
            readonly property bool isArtist: modelData.kind === "artist"
            readonly property bool isRadio: modelData.kind === "radio"
            x: grid.cols.cellX(index)
            y: grid.cols.cellY(index, grid.cardHeight)
            width: grid.cols.w
            height: grid.cardHeight

            Slab {
                anchors.fill: parent
                radius: Theme.r(20)
                hot: hov.containsMouse
            }

            MouseArea {
                id: hov
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: grid.picked(card.modelData, card.index)
            }

            CoverArt {
                id: img
                x: 10
                y: 10
                width: card.width - 20
                height: card.width - 20
                radius: card.isArtist ? width / 2 : 14
                pixels: 360
                app: grid.app
                cover: card.modelData.cover || ""
                seed: card.modelData.title || card.modelData.name || ""
                icon: card.isArtist ? "person"
                    : card.isRadio ? "wifi"
                    : card.modelData.kind === "podcast" ? "mic"
                    : card.modelData.kind === "playlist" || card.modelData.kind === "mix" ? "playlist"
                    : "disc"
            }

            // Floating play button on hover (does not shift layout: space is already reserved)
            RoundButton {
                visible: hov.containsMouse
                anchors.right: img.right
                anchors.bottom: img.bottom
                anchors.margins: 8
                size: 38
                filled: true
                icon: "play"
                tip: qsTr("Play")
                onClicked: grid.playPicked(card.modelData, card.index)
            }

            Column {
                x: 12
                y: img.y + img.height + 8
                width: card.width - 24
                spacing: 2
                Say {
                    width: parent.width
                    size: 14
                    strong: 640
                    horizontalAlignment: card.isArtist ? Text.AlignHCenter : Text.AlignLeft
                    text: card.modelData.title || card.modelData.name || ""
                }
                Say {
                    width: parent.width
                    size: 12
                    quiet: true
                    horizontalAlignment: card.isArtist ? Text.AlignHCenter : Text.AlignLeft
                    text: card.modelData.subtitle || card.modelData.artist || (card.modelData.count ? Format.plural(card.modelData.count, qsTr("song"), qsTr("songs")) : "")
                }
            }
        }
    }
}
