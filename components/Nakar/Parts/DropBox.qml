import QtQuick
import QtQuick.Shapes

// A box with what is chosen and a triangle: `activated(from)` opens its menu.
Rectangle {
    id: box
    property string text: ""
    property bool open: false
    signal activated(Item from)
    implicitWidth: word.implicitWidth + 58; implicitHeight: 34
    radius: Theme.angular ? 0 : 10
    color: mouse.containsMouse || open ? Theme.mix(Theme.tile, Theme.cream, 0.06) : Theme.tile
    Text { id: word; x: 14; width: parent.width - 44; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; text: box.text; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
    Shape {
        anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; width: 12; height: 8; rotation: box.open ? 180 : 0; preferredRendererType: Shape.CurveRenderer
        ShapePath { strokeWidth: -1; fillColor: Theme.cream; PathSvg { path: "M0 0 H12 L6 8 Z" } }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: box.activated(box) }
}
