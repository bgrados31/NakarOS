import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    color: Qt.alpha(c.surface, 0.88)
    Column {
        anchors { top: parent.top; topMargin: 14; horizontalCenter: parent.horizontalCenter }
        spacing: 10
        Text { anchors.horizontalCenter: parent.horizontalCenter; text: "ABIERTAS"; color: root.c.muted; font { family: root.nakar.theme.font; pixelSize: 11; bold: true } }
        Repeater {
            model: root.nakar.windows.model
            Rectangle {
                id: task
                required property var model
                required property int index
                width: 56; height: 56; color: root.c.raised
                opacity: model.IsMinimized ? 0.5 : 1
                border { width: model.IsActive ? 2 : 1; color: model.IsActive ? root.c.accent : root.c.line }
                Kirigami.Icon { anchors.centerIn: parent; width: 34; height: 34; source: task.model.decoration }
                MouseArea { anchors.fill: parent; onClicked: root.nakar.windows.toggle(task.index) }
            }
        }
    }
}
