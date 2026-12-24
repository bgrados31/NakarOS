// What an island shows when opened. Loaded on open and dropped once closed; scrolls if it does not fit.
import QtQuick

Flickable {
    id: root
    property bool open: false
    property real wide: 300
    property real margin: 16
    property real limit: 9999
    property Component piece
    readonly property real tall: Math.min(limit, inside.item ? inside.item.implicitHeight : 0)
    x: margin; y: margin; width: wide; height: tall
    contentHeight: inside.item ? inside.item.implicitHeight : 0; interactive: contentHeight > height + 1
    boundsBehavior: Flickable.StopAtBounds
    opacity: open ? 1 : 0; visible: opacity > 0
    Behavior on opacity { NumberAnimation { duration: root.open ? 240 : 110 } }
    MouseArea { width: root.width; height: Math.max(root.height, root.contentHeight) }      // clicking an empty gap does not close it
    Loader { id: inside; width: root.wide; active: root.visible; sourceComponent: root.piece }
}
