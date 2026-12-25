import QtQuick
import Nakar.Parts

// Standalone switch, for when its label is already beside it. With label and description, use Toggle.
Rectangle {
    id: sw
    property bool on: false
    property string name: ""
    signal toggled()
    width: Theme.angular ? 46 : 38; height: Theme.angular ? 24 : 22; radius: Theme.r(11)
    color: Theme.angular ? (on ? Theme.fade(Theme.red, 0.25) : Theme.creamA(0.1)) : on ? Theme.red : Theme.creamA(0.16)
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: true
    border { width: Theme.angular ? 1 : activeFocus ? 2 : 0; color: activeFocus ? Theme.fade(Theme.cream, 0.5) : on ? Theme.red : Theme.creamA(0.16) }
    Accessible.role: Accessible.CheckBox; Accessible.name: name; Accessible.checked: on
    Keys.onSpacePressed: toggled()
    Behavior on color { ColorAnimation { duration: 140 } }
    Rectangle { readonly property real gap: Theme.angular ? 4 : 2; x: sw.on ? sw.width - width - gap : gap; y: gap; width: sw.height - 2 * gap; height: width; radius: Theme.r(9); color: Theme.angular ? (sw.on ? Theme.red : Theme.creamA(0.6)) : sw.on ? Theme.redText : Theme.dark ? Theme.cream : "#ffffff"; Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 160; easing.type: Easing.OutCubic } } }
    MouseArea { anchors.fill: parent; anchors.margins: -5; cursorShape: Qt.PointingHandCursor; onClicked: sw.toggled() }
}
