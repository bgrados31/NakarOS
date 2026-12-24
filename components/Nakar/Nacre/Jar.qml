import QtQuick
import QtQuick.Effects
import Nakar.Parts

// A jar with water up to `level` (0 to 1). Whatever is declared inside sits on top, centered.
Item {
    id: jar
    default property alias inside: over.data
    property real level: 0
    property bool running: false
    property string seed: ""
    property real radius: Math.min(26, width * 0.28)
    Rectangle { anchors.fill: parent; radius: jar.radius; color: Theme.creamA(Theme.dark ? 0.07 : 0.05) }
    Item {
        id: water
        anchors.fill: parent
        layer.enabled: true
        layer.effect: MultiEffect { maskEnabled: true; maskSource: shape; maskThresholdMin: 0.5; maskSpreadAtMin: 1 }
        Tide { anchors.fill: parent; level: jar.level; running: jar.running; seed: jar.seed; force: Theme.dark ? 0.85 : 0.8 }
    }
    Item { id: shape; anchors.fill: parent; layer.enabled: true; visible: false; Rectangle { anchors.fill: parent; radius: jar.radius; color: "black" } }
    // the glass sheen
    Rectangle { anchors.fill: parent; radius: jar.radius; color: "transparent"; border.width: 1; border.color: Theme.dark ? Theme.creamA(0.16) : Qt.rgba(1, 1, 1, 0.9) }
    Rectangle { x: jar.width * 0.12; y: jar.height * 0.12; width: 4; height: jar.height * 0.32; radius: 2; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.16 : 0.55) }
    Item { id: over; anchors.fill: parent }
}
