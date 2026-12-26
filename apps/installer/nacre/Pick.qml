// One of several ways of doing something, in a row: what it is, what it means, and whether it is the one we would choose. Inside a Section.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: pick
    property string icon: ""
    property string name: ""
    property string what: ""
    property bool best: false
    property bool on: false
    signal picked()
    width: parent ? parent.width : 0; height: Math.max(64, words.height + 24)
    activeFocusOnTab: true
    Accessible.role: Accessible.RadioButton; Accessible.name: name; Accessible.description: what; Accessible.checked: on
    Keys.onSpacePressed: picked()
    Rectangle { anchors.fill: parent; radius: 14; color: pick.on ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.12) : Theme.creamA(touch.containsMouse || pick.activeFocus ? 0.05 : 0) }
    Rectangle { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 40; height: 40; radius: 13; color: pick.on ? Theme.fade(Theme.red, 0.18) : Theme.creamA(0.07); VIcon { anchors.centerIn: parent; name: pick.icon || "file"; size: 20; color: pick.on ? Theme.accentText : Theme.cream } }
    Column {
        id: words
        x: 68; width: parent.width - x - 52; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        Row {
            spacing: 8
            Say { size: 14.5; strong: 640; width: Math.min(implicitWidth, words.width - (tag.visible ? tag.width + 8 : 0)); text: pick.name }
            Rectangle { id: tag; visible: pick.best; anchors.verticalCenter: parent.verticalCenter; width: told.implicitWidth + 16; height: 20; radius: 10; color: Theme.fade(Theme.teal, 0.16); Say { id: told; anchors.centerIn: parent; size: 11; strong: 660; color: Theme.teal; text: qsTr("Recommended") } }
        }
        Say { width: parent.width; quiet: true; size: 13; wrapMode: Text.Wrap; maximumLineCount: 3; text: pick.what }
    }
    Dot { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } on: pick.on }
    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: pick.picked() }
}
