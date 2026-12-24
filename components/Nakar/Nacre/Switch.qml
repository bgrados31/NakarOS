import QtQuick
import Nakar.Parts

// Standalone switch, for when its label is already beside it. With label and description, use Toggle.
Rectangle {
    id: sw
    property bool on: false
    property string name: ""
    signal toggled()
    width: 38; height: 22; radius: 11
    color: on ? Theme.red : Theme.creamA(0.16)
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: true
    border { width: activeFocus ? 2 : 0; color: Theme.fade(Theme.cream, 0.5) }
    Accessible.role: Accessible.CheckBox; Accessible.name: name; Accessible.checked: on
    Keys.onSpacePressed: toggled()
    Behavior on color { ColorAnimation { duration: 140 } }
    Rectangle { x: sw.on ? 18 : 2; y: 2; width: 18; height: 18; radius: 9; color: sw.on ? Theme.redText : Theme.dark ? Theme.cream : "#ffffff"; Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 160; easing.type: Easing.OutCubic } } }
    MouseArea { anchors.fill: parent; anchors.margins: -5; cursorShape: Qt.PointingHandCursor; onClicked: sw.toggled() }
}
