import QtQuick

// Title of a home page row, centered between two lines. `note`, a gold detail beside it.
Item {
    id: head
    property string text: ""
    property string note: ""
    height: 22
    Row {
        id: title
        anchors.centerIn: parent; spacing: 12
        Text { text: head.text; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; anchors.verticalCenter: parent.verticalCenter }
        Rectangle { visible: noteText.visible; width: 1; height: 16; color: Theme.lineA(0.4); anchors.verticalCenter: parent.verticalCenter }
        Text {
            id: noteText
            visible: head.note !== "" && head.width >= 330
            text: head.note; color: Theme.gold; font.family: Theme.ui; font.pixelSize: 18; font.weight: Font.DemiBold; font.letterSpacing: 1.5
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    Repeater {
        model: [0, 1]
        delegate: Item {
            required property int modelData
            visible: width >= 30
            anchors.verticalCenter: parent.verticalCenter
            width: (head.width - title.width) / 2 - 24; height: 2
            x: modelData === 0 ? 0 : head.width - width
            Rectangle { x: parent.modelData === 0 ? 0 : parent.width - 10; width: 10; height: 2; color: Theme.creamA(0.6) }
            Rectangle { x: parent.modelData === 0 ? 24 : 0; width: parent.width - 24; height: 1; y: 0.5; color: Theme.creamA(0.25) }
        }
    }
}
