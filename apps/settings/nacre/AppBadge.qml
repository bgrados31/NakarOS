import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

// App icon badge (uses the system icon if available, otherwise a glyph or initial).
Rectangle {
    id: badge
    property string iconName: ""
    property string label: ""
    property string fallbackIcon: "gear"
    property int size: 26

    readonly property string resolved: iconName ? Quickshell.iconPath(iconName, true) : ""

    width: size
    height: size
    radius: Math.round(size * 0.32)
    color: Theme.creamA(0.08)

    Image {
        id: img
        visible: badge.resolved !== "" && status === Image.Ready
        anchors.centerIn: parent
        width: badge.size - 6
        height: badge.size - 6
        source: badge.resolved
        sourceSize.width: badge.size - 6
        sourceSize.height: badge.size - 6
        smooth: true
        asynchronous: true
    }

    VIcon {
        visible: !img.visible && badge.fallbackIcon !== ""
        anchors.centerIn: parent
        name: badge.fallbackIcon
        size: Math.round(badge.size * 0.54)
        color: Theme.muted
    }

    Say {
        visible: !img.visible && badge.fallbackIcon === "" && badge.label !== ""
        anchors.centerIn: parent
        size: Math.round(badge.size * 0.48)
        strong: 650
        color: Theme.muted
        text: badge.label ? badge.label.charAt(0).toUpperCase() : ""
    }
}
