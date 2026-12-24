import QtQuick

// A small icon inside a ring; accompanies a size or an action.
Rectangle {
    property real size: 15
    property string name: "mark"
    property color tint: Theme.cream
    width: size; height: size; radius: size / 2
    color: "transparent"; border.width: 1.4; border.color: tint
    VIcon { anchors.centerIn: parent; name: parent.name; size: Math.round(parent.size / 2); color: parent.tint }
}
