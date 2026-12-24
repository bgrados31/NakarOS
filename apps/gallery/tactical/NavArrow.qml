import QtQuick
import Nakar.Parts
import QtQuick.Shapes

// Previous / next: a slim chevron in the margin beside the file, or over its edge (on a dark strip)
// when the margins are too thin.
Item {
    id: nav
    property int dir: 1               // -1 previous, 1 next
    property bool inside: false
    signal clicked
    width: inside ? 40 : 54; height: 90
    opacity: mouse.containsMouse ? 1 : inside ? 0.75 : 0.5
    Behavior on opacity { NumberAnimation { duration: 120 } }
    Rectangle { visible: nav.inside; anchors.fill: parent; color: Theme.navA(0.45) }
    Shape {
        anchors.centerIn: parent; width: 20; height: 40
        ShapePath {
            strokeWidth: 2.4; strokeColor: mouse.containsMouse ? Theme.white : Theme.cream; fillColor: "transparent"
            capStyle: ShapePath.FlatCap; joinStyle: ShapePath.MiterJoin
            PathSvg { path: nav.dir < 0 ? "M18 2 L2 20 L18 38" : "M2 2 L18 20 L2 38" }
        }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: nav.clicked() }
}
