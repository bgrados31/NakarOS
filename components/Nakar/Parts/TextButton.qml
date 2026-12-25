import QtQuick
import QtQuick.Shapes

// Text button: filled (`filled`) or not. Cut corner and border in angular themes; a pill in the others.
Item {
    id: btn
    property string text: ""
    property bool filled: false
    signal clicked()
    implicitWidth: label.implicitWidth + (Theme.angular ? 32 : 40); implicitHeight: Theme.angular ? 34 : 38
    opacity: enabled ? 1 : 0.4
    readonly property bool hot: mouse.containsMouse && enabled
    readonly property color fill: filled ? (hot ? Qt.lighter(Theme.red, 1.1) : Theme.red) : Theme.angular ? (hot ? Theme.creamA(0.1) : "transparent") : Theme.creamA(hot ? 0.13 : 0.08)
    readonly property color line: filled ? "transparent" : Theme.creamA(hot ? 0.8 : 0.4)
    Rectangle { visible: !Theme.angular; anchors.fill: parent; radius: height / 2; color: btn.fill }
    Shape {
        visible: Theme.angular
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            fillColor: btn.fill; strokeColor: btn.line; strokeWidth: 1
            startX: 0.5; startY: 0.5
            PathLine { x: btn.width - 0.5; y: 0.5 }
            PathLine { x: btn.width - 0.5; y: btn.height - 8 }
            PathLine { x: btn.width - 8; y: btn.height - 0.5 }
            PathLine { x: 0.5; y: btn.height - 0.5 }
            PathLine { x: 0.5; y: 0.5 }
        }
    }
    Text {
        id: label
        anchors.centerIn: parent
        width: Math.min(implicitWidth, btn.width - 12); elide: Text.ElideRight
        text: Theme.phrase(btn.text)
        font.family: Theme.ui; font.pixelSize: Theme.angular ? 13 : 14; font.weight: Theme.angular ? Font.Bold : 640; font.letterSpacing: Theme.angular ? 1.5 : 0; font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
        color: btn.filled ? Theme.redText : Theme.cream
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: btn.clicked() }
}
