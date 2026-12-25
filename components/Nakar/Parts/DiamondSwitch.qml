import QtQuick
import QtQuick.Shapes

// On or off, for angular themes: a diamond that slides inside a pointed frame, and its name. `lights`: on, it is lit; without it, it is a choice between two.
Item {
    id: root
    property string text: ""
    property bool on: false
    property bool lights: true
    property string tip: ""
    signal toggled()
    implicitWidth: 44 + (text ? word.implicitWidth + 12 : 0); implicitHeight: 26
    width: implicitWidth; height: implicitHeight
    opacity: enabled ? 1 : 0.4
    Shape {
        width: 44; height: 22; anchors.verticalCenter: parent.verticalCenter; preferredRendererType: Shape.CurveRenderer
        ShapePath { strokeWidth: 1.5; strokeColor: root.on && root.lights ? Theme.teal : Theme.creamA(mouse.containsMouse ? 1 : 0.8); fillColor: Theme.navA(0.5); PathSvg { path: "M11 1 H33 L43 11 L33 21 H11 L1 11 Z" } }
    }
    Rectangle { width: 11; height: 11; rotation: 45; anchors.verticalCenter: parent.verticalCenter; x: root.on ? 26 : 7; color: root.on ? Theme.teal : Theme.creamA(0.8); Behavior on x { NumberAnimation { duration: 140 } } }
    Text { id: word; x: 56; anchors.verticalCenter: parent.verticalCenter; text: root.text; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 0.6 }
    MouseArea { id: mouse; anchors.fill: parent; anchors.margins: -4; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.toggled() }
    Tip { shown: mouse.containsMouse; text: root.tip }
}
