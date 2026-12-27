// Everything that can be pressed: at rest, under the pointer, chosen, and with the keyboard on it. One look for all.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Rectangle {
    id: tap
    property bool on: false
    property bool bare: false            // without a background until the pointer comes
    property bool grave: false           // something is lost with it
    property string name: ""             // for whoever does not see the screen
    property int role: Accessible.Button
    readonly property bool hot: touch.containsMouse && enabled
    readonly property color ink: on ? Ink.deep : grave ? Ink.bad : Ink.foam
    readonly property color faint: on ? Ink.soft : Ink.dim
    signal clicked()
    signal entered()
    radius: 24
    color: on ? hot ? "white" : Ink.foam : hot ? Ink.over : bare ? "transparent" : Ink.fill
    border { width: 1; color: on ? Ink.foam : grave ? Qt.rgba(1, 0.48, 0.34, 0.6) : hot && !bare ? "#5cd6f0f0" : bare ? "transparent" : Ink.line }
    Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 160 } }
    activeFocusOnTab: enabled
    Accessible.role: role; Accessible.name: name; Accessible.checked: on
    Keys.onSpacePressed: clicked()
    Keys.onReturnPressed: clicked()
    Rectangle { visible: tap.activeFocus; anchors { fill: parent; margins: -4 } radius: tap.radius + 4; color: "transparent"; border { width: 2; color: "#ccecf7f5" } }
    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: tap.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: tap.clicked(); onEntered: tap.entered() }
}
