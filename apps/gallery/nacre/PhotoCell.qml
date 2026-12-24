import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A photo in the grid. The circle selects it; with anything already selected, clicking anywhere also selects.
Item {
    id: cell
    required property var lib
    property var it: null
    property bool picked: false
    property bool picking: false         // at least one item is selected
    property bool ring: false            // keyboard focus is on it
    property bool fav: false
    property string thumb: ""
    property real corner: width < 110 ? 6 : 12
    property var asked: null
    signal opened()
    signal toggled(bool range)
    signal menu(real x, real y)
    onItChanged: want()
    Component.onCompleted: want()
    Component.onDestruction: if (asked) lib.drop(asked, cell)
    function want() {
        if (asked && it && asked.path === it.path && asked.mtime === it.mtime) return;
        if (asked) lib.drop(asked, cell);
        asked = it; thumb = "";
        if (it) lib.ask(it, cell);
    }
    readonly property bool hot: mouse.containsMouse || pick.containsMouse
    Item {
        anchors.fill: parent
        anchors.margins: cell.picked ? Math.min(12, cell.width * 0.07) : 0
        Behavior on anchors.margins { enabled: !Theme.plain; NumberAnimation { duration: 150; easing.type: Easing.OutCubic } }
        RoundImage {
            id: pic
            anchors.fill: parent
            source: cell.thumb; radius: cell.corner; pixels: 512
            icon: !cell.it ? "" : cell.it.video ? "video" : cell.thumb !== "" || !cell.it.w ? "image" : ""
            zoom: cell.hot && !cell.picking ? 1.04 : 1
        }
        Rectangle { visible: cell.picked || cell.ring; anchors.fill: parent; radius: cell.corner; color: cell.picked ? Theme.fade(Theme.red, 0.12) : "transparent"; border.width: 3; border.color: Theme.red }
    }
    // video duration
    Rectangle {
        visible: !!cell.it && cell.it.video && cell.width >= 90
        anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 8
        width: len.implicitWidth + (cell.it && cell.it.dur ? 26 : 20); height: 20; radius: 10; color: Qt.rgba(0, 0, 0, 0.55)
        VIcon { x: 6; anchors.verticalCenter: parent.verticalCenter; name: "play"; size: 11; color: "#ffffff" }
        Say { id: len; x: 20; anchors.verticalCenter: parent.verticalCenter; size: 11; strong: 640; color: "#ffffff"; text: cell.it && cell.it.dur ? Format.clock(cell.it.dur) : "" }
    }
    VIcon { visible: cell.fav && cell.width >= 80; x: 8; anchors.bottom: parent.bottom; anchors.bottomMargin: 8; name: "heartFill"; size: 16; color: "#ffffff"; opacity: 0.95 }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: ev => {
            if (ev.button === Qt.RightButton) cell.menu(ev.x, ev.y);
            else if (cell.picking || ev.modifiers & (Qt.ControlModifier | Qt.ShiftModifier)) cell.toggled(!!(ev.modifiers & Qt.ShiftModifier));
            else cell.opened();
        }
        onPressAndHold: cell.toggled(false)
    }
    Rectangle {
        visible: (cell.hot || cell.picking) && cell.width >= 60
        x: 8; y: 8; width: 24; height: 24; radius: 12
        color: cell.picked ? Theme.red : Qt.rgba(0, 0, 0, 0.32); border.width: cell.picked ? 0 : 1.5; border.color: "#ffffff"
        VIcon { visible: cell.picked; anchors.centerIn: parent; name: "check"; size: 16; weight: 2.6; color: Theme.redText }
        MouseArea { id: pick; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: ev => cell.toggled(!!(ev.modifiers & Qt.ShiftModifier)) }
    }
}
