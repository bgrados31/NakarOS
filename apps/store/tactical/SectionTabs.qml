import QtQuick
import Nakar.Parts

// Left-aligned section tabs on a hairline: bright cream with teal underline when active, dim otherwise.
Item {
    id: st
    property var tabs: []              // [{ key, name }]
    property string current: ""
    signal pick(string key)
    height: 40
    Row {
        id: row
        anchors.verticalCenter: parent.verticalCenter
        spacing: st.width < 420 ? 16 : 28
        Repeater {
            model: st.tabs
            delegate: Item {
                id: tab
                required property var modelData
                readonly property bool on: modelData.key === st.current
                width: label.implicitWidth
                height: st.height
                Text {
                    id: label
                    anchors.verticalCenter: parent.verticalCenter
                    text: tab.modelData.name
                    color: tab.on || tm.containsMouse ? Theme.cream : Theme.creamA(0.5)
                    font.family: Theme.ui
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                    font.letterSpacing: 1
                }
                Rectangle {
                    visible: tab.on
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 4
                    width: parent.width
                    height: 2
                    color: Theme.teal
                }
                MouseArea {
                    id: tm
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: st.pick(tab.modelData.key)
                }
            }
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
