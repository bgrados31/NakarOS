import QtQuick
import Nakar.Parts

// Angular tactical block (sharp corners, optional 3 px red bar, colors always from Theme).
Item {
    id: blk
    default property alias content: inner.data
    property string title: ""
    property string badge: ""
    property bool accentTop: false
    property bool highlighted: false

    width: parent ? parent.width : 320
    implicitHeight: (title !== "" ? 34 : 0) + inner.implicitHeight + 28
    height: implicitHeight

    Rectangle {
        anchors.fill: parent
        color: Theme.panel
        border.width: blk.highlighted ? 2 : 1
        border.color: blk.highlighted ? Theme.red : Theme.creamA(0.16)
    }

    Rectangle {
        visible: blk.accentTop || blk.highlighted
        width: parent.width; height: 3; color: Theme.red
    }

    Item {
        visible: blk.title !== ""
        x: 16; y: 12
        width: parent.width - 32
        height: 22
        Row {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 8
            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 3; height: 14; color: Theme.red }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: blk.title.toUpperCase()
                color: Theme.white
                font.family: Theme.display
                font.pixelSize: 16
                font.letterSpacing: 1
                font.weight: Font.Bold
            }
            Text {
                visible: blk.badge !== ""
                anchors.verticalCenter: parent.verticalCenter
                text: blk.badge.toUpperCase()
                color: Theme.teal
                font.family: Theme.ui
                font.pixelSize: 11
                font.weight: Font.DemiBold
            }
        }
    }

    Column {
        id: inner
        x: 16
        y: blk.title !== "" ? 42 : 14
        width: Math.max(0, blk.width - 32)
        spacing: 10
    }
}
