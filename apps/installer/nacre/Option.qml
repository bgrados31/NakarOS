// One option among several: icon, name, and what it means. With `parts`, how the disk is or would be, in a strip below.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Item {
    id: opt
    property string icon: ""
    property string name: ""
    property string what: ""
    property bool on: false
    property bool grave: false
    signal picked()
    property var parts: null
    height: parts ? 112 : 80
    opacity: enabled ? 1 : 0.4
    activeFocusOnTab: enabled
    Accessible.role: Accessible.RadioButton; Accessible.name: name; Accessible.description: what; Accessible.checked: on
    Keys.onSpacePressed: picked()
    Slab { anchors.fill: parent; hot: touch.containsMouse; picked: opt.on; focused: opt.activeFocus }
    Rectangle {
        x: 16; y: 16; width: 48; height: 48; radius: 16; color: opt.grave ? Theme.fade(Theme.danger, 0.16) : Theme.creamA(0.07)
        VIcon { anchors.centerIn: parent; name: opt.icon || "file"; size: 24; color: opt.grave ? Theme.danger : Theme.cream }
    }
    Column {
        x: 80; width: parent.width - 80 - 48; y: 40 - height / 2; spacing: 1
        Say { width: parent.width; size: 15; strong: 660; text: opt.name }
        Say { width: parent.width; quiet: true; size: 12.5; wrapMode: Text.Wrap; maximumLineCount: 2; text: opt.what }
    }
    Dot { x: parent.width - width - 16; y: 40 - height / 2; on: opt.on }
    DiskBar { visible: !!opt.parts; x: 16; y: 80; width: parent.width - 32; height: 16; activeFocusOnTab: false; parts: opt.parts || [] }
    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: opt.picked() }
}
