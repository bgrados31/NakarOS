import QtQuick
import QtQuick.Shapes

// Gold tag: "NEW", "PLAYING".
Item {
    id: tag
    property alias text: label.text
    width: label.implicitWidth + 36; height: 22
    Shape {
        visible: Theme.angular
        anchors.fill: parent
        ShapePath {
            strokeWidth: -1
            fillGradient: LinearGradient { x1: 0; y1: 0; x2: tag.width; y2: 0
                GradientStop { position: 0; color: Qt.darker(Theme.gold, 1.2) } GradientStop { position: 1; color: Theme.gold } }
            PathSvg { path: "M0 0 H" + (tag.width - 6) + " L" + tag.width + " 11 L" + (tag.width - 6) + " 22 H0 Z" }
        }
    }
    Rectangle { visible: !Theme.angular; anchors.fill: parent; radius: 11; color: Theme.red }
    Text {
        id: label
        x: Theme.angular ? 16 : 18; anchors.verticalCenter: parent.verticalCenter
        color: Theme.angular ? "#1b1406" : Theme.redText
        font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.5
    }
}
