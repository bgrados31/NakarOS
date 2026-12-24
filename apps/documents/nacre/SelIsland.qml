import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

SelBar {
    id: bar
    width: row.implicitWidth + 8; height: 44
    Glass { anchors.fill: parent; tint: 0.94 }
    Row {
        id: row
        x: 4; y: 4; spacing: 2
        Repeater {
            model: bar.dots
            Item {
                id: one
                required property string modelData
                width: 28; height: 36
                Rectangle { anchors.centerIn: parent; width: dot.containsMouse ? 22 : 18; height: width; radius: width / 2; color: one.modelData; border.width: 1; border.color: Theme.creamA(0.2) }
                MouseArea { id: dot; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bar.paint(one.modelData) }
                Tip { shown: dot.containsMouse && !bar.note; text: qsTr("Highlight") }
            }
        }
        Repeater { model: bar.acts; RoundButton { required property var modelData; icon: modelData.icon; tip: modelData.name; danger: !!modelData.danger; onClicked: bar.app.actions.act(modelData.act) } }
    }
}
