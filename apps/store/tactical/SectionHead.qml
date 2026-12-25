import QtQuick
import Nakar.Parts

// Left-aligned section heading: cream title, thin divider, gold detail, and hairline to the right edge.
Item {
    id: st
    property string title: ""
    property string extra: ""
    height: 30
    Row {
        id: row
        anchors.verticalCenter: parent.verticalCenter
        spacing: 12
        Text {
            id: titleText
            width: Math.min(implicitWidth, st.width)
            elide: Text.ElideRight
            text: st.title
            color: Theme.cream
            font.family: Theme.ui
            font.pixelSize: 16
            font.weight: Font.DemiBold
            font.letterSpacing: 1
        }
        Rectangle {
            visible: extraText.visible
            width: 1
            height: 14
            color: Theme.lineA(0.4)
            anchors.verticalCenter: parent.verticalCenter
        }
        Text {
            id: extraText
            readonly property real room: st.width - titleText.width - 25
            visible: st.extra !== "" && room >= 24
            width: Math.min(implicitWidth, Math.max(0, room))
            elide: Text.ElideRight
            text: st.extra
            color: Theme.gold
            font.family: Theme.ui
            font.pixelSize: 15
            font.weight: Font.DemiBold
            font.letterSpacing: 1
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    Rectangle {
        x: row.width + 18
        anchors.verticalCenter: parent.verticalCenter
        width: Math.max(0, st.width - x)
        height: 1
        color: Theme.lineA(0.14)
    }
}
