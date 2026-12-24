import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."

// A sidebar row: place, favorite, drive, or tree folder. Click to navigate; middle-click for new tab;
// anything dropped onto it moves inside.
Item {
    id: row
    required property var app
    property string label: ""
    property string path: ""
    property string icon: "folder"
    property string note: ""              // extra value on the right
    property int depth: 0
    property bool canOpen: false          // tiene ▸
    property bool isOpen: false
    property real used: -1                // how full a drive is; -1 if not a drive
    property var menu: null               // function: right-click menu actions if different from defaults
    readonly property bool here: app.dir === path && path !== ""
    readonly property bool hot: mouse.containsMouse || spot.containsDrag
    default property alias extra: side.data
    signal toggled()
    signal clicked()
    onClicked: app.navigate(path)
    width: parent ? parent.width : 200; height: visible ? (used >= 0 ? 38 : 30) : 0

    Rectangle {
        anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 8; radius: Math.min(Theme.radius, 6)
        color: spot.containsDrag ? Theme.fade(Theme.red, 0.25) : Theme.creamA(row.here ? 0.1 : row.hot ? 0.055 : 0)
        Rectangle { visible: row.here; width: Theme.angular ? 2 : 3; height: Theme.angular ? parent.height : 16; radius: Theme.angular ? 0 : 1.5; anchors.verticalCenter: parent.verticalCenter; color: Theme.red }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
        onClicked: ev => {
            if (ev.button === Qt.LeftButton) return row.clicked();
            if (!row.path) return;
            if (ev.button === Qt.MiddleButton) return row.app.newTab(row.path);
            const p = mapToItem(null, ev.x, ev.y);
            row.app.menu.openAt(p.x, p.y, row.menu ? row.menu() : row.app.placeMenu(row.path));
        }
        onDoubleClicked: if (row.canOpen) row.toggled()
    }
    DropSpot {
        id: spot
        anchors.fill: parent; app: row.app; path: row.path; enabled: row.path !== ""
        opens: !row.app.isVirtual(row.path) && (!row.here || (row.canOpen && !row.isOpen))
        onWaited: { if (row.canOpen && !row.isOpen) row.toggled(); if (!row.here) row.app.navigate(row.path); }
    }
    Item {
        id: fold
        x: 8 + row.depth * 14; width: 18; height: 30
        VIcon { visible: row.canOpen; anchors.centerIn: parent; name: "tri"; size: 8; opacity: foldMouse.containsMouse ? 1 : 0.5; rotation: row.isOpen ? 90 : 0; Behavior on rotation { NumberAnimation { duration: 140 } } }
        MouseArea { id: foldMouse; anchors.fill: parent; enabled: row.canOpen; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.toggled() }
    }
    VIcon { id: sign; anchors.left: fold.right; anchors.leftMargin: 3; y: 7.5; name: row.icon; size: 15; color: Theme.creamA(row.here ? 1 : 0.75) }
    Text {
        id: word
        anchors.left: sign.right; anchors.leftMargin: 9; anchors.right: tail.left; anchors.rightMargin: 6; height: 30; verticalAlignment: Text.AlignVCenter
        text: row.label; elide: Text.ElideRight
        color: Theme.creamA(row.here || row.hot ? 1 : 0.76); font.family: Theme.ui; font.pixelSize: 13; font.weight: row.here ? Font.DemiBold : Font.Normal
    }
    Row {
        id: tail
        anchors.right: parent.right; anchors.rightMargin: 14; height: 30; spacing: 4
        Text { anchors.verticalCenter: parent.verticalCenter; visible: row.note !== ""; text: row.note; color: Theme.muted; font.family: Theme.cond; font.pixelSize: 12 }
        Item { id: side; anchors.verticalCenter: parent.verticalCenter; width: childrenRect.width; height: childrenRect.height }
    }
    Bar { visible: row.used >= 0; anchors.left: word.left; anchors.right: parent.right; anchors.rightMargin: 16; y: 28; implicitHeight: 3; height: 3; value: row.used; tint: row.used > 0.9 ? Theme.danger : Theme.angular ? Theme.creamA(0.6) : Theme.red }
}
