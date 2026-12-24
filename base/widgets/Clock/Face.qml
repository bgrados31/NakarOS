import QtQuick

Column {
    id: root
    required property var w
    readonly property var t: w.nakar.theme
    Text {
        text: root.w.hour; color: root.t.colors.accent; width: root.width; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 12
        font { family: root.t.font; pixelSize: root.height * (root.w.date ? .55 : .75); bold: true }
    }
    Text {
        visible: text !== ""; text: root.w.date; color: root.t.colors.muted; width: root.width; elide: Text.ElideRight
        font { family: root.t.font; pixelSize: root.height * .18 }
    }
}
