import QtQuick
import Nakar.Parts

// A title and its offers in a row that slides sideways. At its right, what can be done with all of them.
Column {
    id: row
    required property var app
    property string title: ""
    property var items: []
    property string action: ""
    signal picked(var item, int index)
    signal playPicked(var item, int index)
    signal acted()
    visible: items.length > 0
    spacing: 8
    Item {
        width: parent.width; height: head.implicitHeight
        Words { id: head; width: Math.min(implicitWidth, parent.width - (all.visible ? all.width + 16 : 0)); big: true; text: row.title.toUpperCase(); font.pixelSize: 34 }
        BigButton { id: all; visible: row.action !== ""; small: true; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; text: row.action; onClicked: row.acted() }
    }
    ListView {
        id: view
        width: parent.width; height: 248
        orientation: ListView.Horizontal; spacing: 16; clip: true; boundsBehavior: Flickable.StopAtBounds
        model: row.items
        delegate: Item {
            required property var modelData
            required property int index
            width: 176; height: 248
            OfferCard { y: 8; app: row.app; item: parent.modelData; onPicked: row.picked(item, parent.index); onPlayPicked: row.playPicked(item, parent.index) }
        }
        // the wheel moves the page; with Shift, or on a touchpad sideways, the row
        MouseArea {
            anchors.fill: parent; acceptedButtons: Qt.NoButton
            onWheel: w => {
                const d = w.modifiers & Qt.ShiftModifier ? w.angleDelta.y || w.angleDelta.x : Math.abs(w.angleDelta.x) > Math.abs(w.angleDelta.y) ? w.angleDelta.x : 0;
                w.accepted = d !== 0;
                if (d) view.contentX = Math.max(0, Math.min(view.contentWidth - view.width, view.contentX - d));
            }
        }
    }
}
