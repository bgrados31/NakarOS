// One option among several: icon or letters, name, and what it means.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: opt
    property string icon: ""
    property string mark: ""
    property string name: ""
    property string what: ""
    property bool on: false
    property bool grave: false
    signal picked()
    height: 80
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: enabled
    Accessible.role: Accessible.RadioButton; Accessible.name: name; Accessible.description: what; Accessible.checked: on
    Keys.onSpacePressed: picked()
    Slab { anchors.fill: parent; hot: touch.containsMouse; picked: opt.on; focused: opt.activeFocus }
    Rectangle {
        x: 16; anchors.verticalCenter: parent.verticalCenter; width: 48; height: 48; radius: 16; color: opt.grave ? Theme.fade(Theme.danger, 0.16) : Theme.creamA(0.07)
        VIcon { visible: opt.icon !== ""; anchors.centerIn: parent; name: opt.icon || "file"; size: 24; color: opt.grave ? Theme.danger : Theme.cream }
        Say { visible: opt.mark !== ""; anchors.centerIn: parent; title: true; size: 18; text: opt.mark }
    }
    Column {
        x: 80; width: parent.width - 80 - 48; anchors.verticalCenter: parent.verticalCenter; spacing: 1
        Say { width: parent.width; size: 15; strong: 660; text: opt.name }
        Say { width: parent.width; quiet: true; size: 12.5; wrapMode: Text.Wrap; maximumLineCount: 2; text: opt.what }
    }
    Dot { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } on: opt.on }
    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: opt.picked() }
}
