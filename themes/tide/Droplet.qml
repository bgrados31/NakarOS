// A droplet: a box that resizes with a short bounce. The glass is drawn separately.
import QtQuick

Item {
    id: root
    required property var nakar
    property real radius: height / 2
    default property alias content: inside.data
    readonly property bool still: nakar.quality === "light"
    component Spring: SpringAnimation { spring: 4.2; damping: .36; mass: 1; epsilon: .3 }
    Behavior on width { enabled: !root.still; Spring {} }
    Behavior on height { enabled: !root.still; Spring {} }
    Behavior on x { enabled: !root.still; Spring {} }
    Behavior on y { enabled: !root.still; Spring {} }
    Item { id: inside; anchors.fill: parent; clip: true }
}
