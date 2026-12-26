import QtQuick
import Nakar.Parts
import ".."

SelBar {
    id: bar
    width: row.implicitWidth + 12; height: 38
    Rectangle { anchors.fill: parent; color: Theme.nav; border.width: 1; border.color: Theme.creamA(0.25) }
    Rectangle { width: parent.width; height: 2; color: Theme.red }
    Row {
        id: row
        x: 6; height: parent.height
        Repeater {
            model: bar.dots
            Item {
                id: one
                required property string modelData
                width: 26; height: parent.height
                Rectangle { anchors.centerIn: parent; width: dot.containsMouse ? 15 : 12; height: width; rotation: 45; color: one.modelData; border.width: 1; border.color: Theme.creamA(0.4) }
                MouseArea { id: dot; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bar.paint(one.modelData) }
                Tip { shown: dot.containsMouse && !bar.note; text: qsTr("Highlight") }
            }
        }
        Repeater { model: bar.acts; BarButton { required property var modelData; anchors.verticalCenter: parent.verticalCenter; icon: modelData.icon; tip: modelData.name; danger: !!modelData.danger; onActivated: bar.app.actions.act(modelData.act) } }
    }
}
