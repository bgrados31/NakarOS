// This theme's own widget. Receives nakar (data and actions from the base) and options (from theme.json).
import QtQuick

Rectangle {
    required property var nakar
    required property var options
    color: nakar.theme.colors.surface
    border.color: nakar.theme.colors.accent
    radius: nakar.theme.radius
    Text {
        anchors.centerIn: parent
        text: nakar.windows.count === 1 ? qsTr("1 open window") : qsTr("%1 open windows").arg(nakar.windows.count)
        color: nakar.theme.colors.text
        font { family: nakar.theme.font; pixelSize: 16 }
    }
}
