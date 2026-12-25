import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// A slanted tab: cream the open one.
Item {
    id: tab
    property string text: ""
    property bool on: false
    property int slant: 10
    signal clicked()
    implicitWidth: words.implicitWidth + 40; implicitHeight: 34
    activeFocusOnTab: true
    Accessible.role: Accessible.PageTab; Accessible.name: text
    Keys.onReturnPressed: clicked()
    Shape {
        anchors.fill: parent
        ShapePath { strokeWidth: -1; fillColor: tab.on ? Theme.cream : Theme.lineA(mouse.containsMouse || tab.activeFocus ? 0.14 : 0.06)
            PathSvg { path: "M" + tab.slant + " 0 H" + tab.width + " L" + (tab.width - tab.slant) + " " + tab.height + " H0 Z" } }
    }
    Words { id: words; anchors.centerIn: parent; text: tab.text.toUpperCase(); color: tab.on ? Theme.nav : Theme.cream; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.2 }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tab.clicked() }
}
