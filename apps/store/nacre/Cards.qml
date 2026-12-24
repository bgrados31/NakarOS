import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Apps in cards, line to line.
Item {
    id: cards
    required property var app
    property var items: []
    readonly property Columns sets: Columns { width: cards.width; want: 330 }
    width: parent ? parent.width : 0
    height: sets.tall(items.length, 104)
    Repeater {
        model: cards.items
        AppCard {
            required property var modelData
            required property int index
            x: cards.sets.cellX(index); y: cards.sets.cellY(index, height); width: cards.sets.w
            app: cards.app; item: modelData
        }
    }
}
