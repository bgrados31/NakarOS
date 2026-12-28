// A droplet: a box that resizes with a short bounce. The glass is drawn separately.
import QtQuick

Item {
    id: root
    required property var nakar
    property real radius: height / 2
    default property alias content: inside.data
    property bool bare: false                // without glass: it rests on something else
    property bool glides: true               // its size changes with a bounce
    property bool slides: true               // and so does its place
    readonly property bool still: nakar.quality === "light"
    component Spring: SpringAnimation { spring: 4.2; damping: .36; mass: 1; epsilon: .3 }
    Behavior on width { enabled: !root.still && root.glides; Spring {} }
    Behavior on height { enabled: !root.still && root.glides; Spring {} }
    Behavior on x { enabled: !root.still && root.slides; Spring {} }
    Behavior on y { enabled: !root.still && root.slides; Spring {} }
    Item { id: inside; anchors.fill: parent; clip: true }
}
