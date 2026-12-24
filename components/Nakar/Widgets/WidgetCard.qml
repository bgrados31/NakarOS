// Background of a widget: a card with the theme's shape and colors. Its content respects its padding.
import QtQuick
import Nakar.Parts

Item {
    id: root
    required property var w
    default property alias inside: gap.data
    property real margin: 16
    property bool loose: w.options.background === false         // no card, directly on the wallpaper
    readonly property var c: w.nakar.theme.colors
    readonly property string family: w.nakar.theme.font
    Rectangle {
        anchors.fill: parent; visible: !root.loose
        radius: root.w.nakar.theme.radius; color: Theme.fade(root.c.surface, w.nakar.quality === "light" ? 1 : .92)
        border { width: 1; color: Theme.fade(root.c.line, .8) }
        readonly property var w: root.w
    }
    Item { id: gap; anchors { fill: parent; margins: root.loose ? 0 : root.margin } }
}
