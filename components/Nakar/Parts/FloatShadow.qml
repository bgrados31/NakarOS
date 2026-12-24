import QtQuick
import QtQuick.Effects

// Shadow of something floating above the scene.
Item {
    RectangularShadow { visible: !Theme.angular; anchors.fill: parent; blur: 40; offset.y: 10; color: Qt.rgba(0, 0.1, 0.13, Theme.dark ? 0.5 : 0.22) }
    Rectangle { id: shade; anchors.fill: parent; color: "#000000"; visible: false }
    MultiEffect {
        visible: Theme.angular
        anchors.fill: shade
        source: shade
        shadowEnabled: true; shadowColor: "#000000"; shadowOpacity: Theme.dark ? 0.75 : 0.35; shadowBlur: 1.0
        shadowVerticalOffset: 14
        autoPaddingEnabled: true
    }
}
