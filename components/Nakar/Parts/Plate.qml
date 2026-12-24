import QtQuick
import QtQuick.Shapes

// Plate behind a button or tab: slanted in angular themes and rounded in the others.
Item {
    id: plate
    property color fill: Theme.cream
    property real skew: 7
    Rectangle { visible: !Theme.angular; anchors.fill: parent; radius: Math.min(Theme.radius, height / 2); color: plate.fill }
    Shape {
        visible: Theme.angular
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeWidth: -1; fillColor: plate.fill
            startX: plate.skew; startY: 0
            PathLine { x: plate.width; y: 0 }
            PathLine { x: plate.width - plate.skew; y: plate.height }
            PathLine { x: 0; y: plate.height }
            PathLine { x: plate.skew; y: 0 }
        }
    }
}
