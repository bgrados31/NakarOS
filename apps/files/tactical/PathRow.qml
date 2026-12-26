import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."

// Current location and actions: sidebar toggle, back, forward, up, path (Ctrl+L to edit), and Tools.
Item {
    id: row
    required property var app
    readonly property alias tools: tools
    readonly property bool narrow: width < 260
    property bool editing: false
    height: 40
    function edit() { field.text = app.inVirtual ? app.homeDir : app.dir; editing = true; field.focusAll(); }

    Row {
        id: moves
        x: row.narrow ? 6 : 12; anchors.verticalCenter: parent.verticalCenter; spacing: 1
        BarButton { icon: "sidebar"; tip: qsTr("Places  ·  F9"); lit: row.app.navShown; onActivated: row.app.toggleNav() }
        BarButton { icon: "back"; tip: qsTr("Back  ·  Alt+←"); files: true; enabled: row.app.pos > 0; onActivated: row.app.actions.act("back") }
        BarButton { visible: row.width >= 420; icon: "forward"; tip: qsTr("Forward  ·  Alt+→"); files: true; enabled: row.app.pos < row.app.hist.length - 1; onActivated: row.app.actions.act("forward") }
        BarButton { icon: "up"; tip: qsTr("Up  ·  Alt+↑"); files: true; enabled: row.app.canUp; onActivated: row.app.actions.act("up") }
    }
    Tools {
        id: tools
        app: row.app
        anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter
        room: row.width - moves.x - moves.width - (row.width < 520 ? 110 : 240) - 30
    }
    Item {
        id: box
        anchors.left: moves.right; anchors.leftMargin: row.narrow ? 4 : 10; anchors.right: tools.left; anchors.rightMargin: row.narrow ? 4 : 12
        anchors.verticalCenter: parent.verticalCenter; height: 28
        Rectangle { anchors.fill: parent; radius: Theme.radius; color: Theme.creamA(over.hovered ? 0.09 : 0.06); border.width: 1; border.color: Theme.creamA(over.hovered ? 0.25 : 0.12) }
        HoverHandler { id: over }
        Item {
            id: way
            visible: !row.editing
            anchors.fill: parent; anchors.leftMargin: 10; anchors.rightMargin: 10; clip: true
            MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onClicked: row.edit() }
            Row {
                x: Math.min(0, way.width - width); anchors.verticalCenter: parent.verticalCenter      // if it does not fit, show the end
                VIcon { visible: Theme.angular && !row.narrow; anchors.verticalCenter: parent.verticalCenter; name: "tri"; size: 7; color: Theme.muted }
                Item { visible: Theme.angular && !row.narrow; width: 9; height: 1 }
                Repeater {
                    model: row.app.crumbs
                    Row {
                        id: seg
                        required property var modelData
                        required property int index
                        readonly property bool last: index === row.app.crumbs.length - 1
                        visible: last || !row.narrow
                        Text { visible: seg.index > 0 && !row.narrow; text: "  /  "; color: Theme.creamA(0.3); font.family: Theme.ui; font.pixelSize: 13 }
                        Text {
                            width: seg.last ? Math.min(implicitWidth, way.width) : implicitWidth; elide: Text.ElideRight
                            text: seg.modelData.label; color: spot.containsDrag ? Theme.red : seg.last || segMouse.containsMouse ? Theme.cream : Theme.muted
                            font.family: Theme.ui; font.weight: seg.last ? Font.DemiBold : Font.Medium; font.pixelSize: 13; font.letterSpacing: Theme.angular ? 1 : 0
                            font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
                            MouseArea { id: segMouse; anchors.fill: parent; anchors.topMargin: -6; anchors.bottomMargin: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.app.navigate(seg.modelData.path) }
                            DropSpot { id: spot; anchors.fill: parent; anchors.margins: -6; app: row.app; path: seg.modelData.path; enabled: !seg.last; onWaited: row.app.navigate(path) }
                        }
                    }
                }
            }
        }
        TextField {
            id: field
            visible: row.editing
            anchors.fill: parent; implicitHeight: 28
            onAccepted: { row.editing = false; row.app.openPath(text); }
            onCancelled: { row.editing = false; row.app.refocus(); }
            input.onActiveFocusChanged: if (!input.activeFocus) row.editing = false
        }
    }
}
