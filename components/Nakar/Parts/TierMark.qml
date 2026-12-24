import QtQuick
import QtQuick.Shapes

// The color mark showing what kind a file is.
Item {
    id: mark
    property color tint: Theme.violet
    width: 29; height: 26
    Shape {
        visible: Theme.angular
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath { strokeWidth: 2.4; strokeColor: mark.tint; fillColor: Theme.fade(mark.tint, 0.18); joinStyle: ShapePath.MiterJoin; PathSvg { path: "M1.6 1.6 H27.2 L14.4 24 Z" } }
        ShapePath { strokeWidth: -1; fillColor: mark.tint; PathSvg { path: "M8.8 6.4 H20 L14.4 16.8 Z" } }
    }
    Rectangle {
        visible: !Theme.angular
        anchors.centerIn: parent; width: 22; height: 22; radius: 11
        color: Theme.fade(mark.tint, 0.18); border.width: 2.4; border.color: mark.tint
        Rectangle { anchors.centerIn: parent; width: 8; height: 8; radius: 4; color: mark.tint }
    }
}
