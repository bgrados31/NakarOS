import QtQuick
import Nakar.Parts

// The card for all grids and lists in NakarOS. Used as a background: Slab { hot: mouse.containsMouse }.
// Always has a border so it is clear where each item starts and ends, and rows stay visually aligned.
Rectangle {
    property bool hot: false             // hovered
    property bool picked: false          // elegida
    property bool focused: false         // where keyboard focus is, without selecting
    property bool drop: false            // with something droppable over it
    objectName: "edge"
    radius: Theme.r(20)
    color: drop ? Theme.fade(Theme.red, 0.22) : picked ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.15) : Theme.angular ? (hot ? Theme.tile : Theme.panel) : Theme.fade(Theme.panel, hot ? 0.95 : 0.6)
    border.width: drop ? 2 : focused && !picked ? 1.5 : 1
    border.color: drop ? Theme.red : picked || focused ? Theme.fade(Theme.red, 0.45) : Theme.creamA(Theme.angular ? hot ? 0.16 : 0.09 : 0.07)
    Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 110 } }
    Rectangle { visible: Theme.angular && parent.picked; width: 3; height: parent.height; color: Theme.red }
}
