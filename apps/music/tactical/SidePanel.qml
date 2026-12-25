import QtQuick
import Nakar.Parts

// The queue, the lyrics or the chapters at the right, over the page, without leaving it.
Rectangle {
    id: side
    required property var app
    property string shown: ""
    signal picked(string id)
    visible: shown !== ""
    color: Theme.fade(Theme.mix(Theme.nav, "#000000", 0.2), 0.98)
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
    Rectangle { width: 1; height: parent.height; color: Theme.creamA(0.12) }
    Row {
        x: 20; y: 14; spacing: 2
        Repeater { model: inner.tabs; CutTab { required property var modelData; text: modelData.label; on: side.shown === modelData.id; onClicked: side.picked(modelData.id) } }
    }
    WindowButton { anchors.right: parent.right; anchors.rightMargin: 10; y: 13; scale: 0.85; onClicked: side.picked("") }
    Panels { id: inner; anchors { fill: parent; topMargin: 62; leftMargin: 14; rightMargin: 14; bottomMargin: 10 } app: side.app; shown: side.shown }
}
