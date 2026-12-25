import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// A button with its word in the font of the titles: filled with a cut corner (`primary`) or only its line. `small` next to a title.
Item {
    id: btn
    property string text: ""
    property string icon: ""
    property bool primary: false
    property bool small: false
    property bool on: false
    signal clicked()
    readonly property bool hot: mouse.containsMouse && enabled
    readonly property int cut: primary ? (small ? 8 : 12) : 0
    readonly property color fill: primary ? (mouse.pressed ? Qt.darker(Theme.red, 1.12) : hot ? Qt.lighter(Theme.red, 1.1) : Theme.red) : hot ? Theme.cream : on ? Theme.creamA(0.14) : "transparent"
    readonly property color ink: primary ? Theme.redText : hot ? Theme.nav : Theme.cream
    implicitWidth: row.implicitWidth + (small ? 28 : 56); implicitHeight: small ? 34 : 46
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: true
    Accessible.role: Accessible.Button; Accessible.name: text
    Keys.onReturnPressed: clicked()
    Shape {
        anchors.fill: parent
        ShapePath { strokeWidth: 1; strokeColor: btn.primary ? "transparent" : Theme.creamA(btn.hot || btn.activeFocus ? 0.9 : 0.45); fillColor: btn.fill
            PathSvg { path: "M0.5 0.5 H" + (btn.width - 0.5) + " V" + (btn.height - 0.5 - btn.cut) + " L" + (btn.width - 0.5 - btn.cut) + " " + (btn.height - 0.5) + " H0.5 Z" } }
    }
    Row {
        id: row
        anchors.centerIn: parent; spacing: 8
        VIcon { visible: btn.icon !== ""; anchors.verticalCenter: parent.verticalCenter; name: btn.icon || "mark"; size: btn.small ? 13 : 16; color: btn.ink }
        Words { visible: btn.text !== ""; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 1; big: true; text: btn.text.toUpperCase(); color: btn.ink; font.pixelSize: btn.small ? 18 : 26; font.letterSpacing: 1 }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: btn.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: btn.clicked() }
}
