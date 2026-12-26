import QtQuick
import QtQuick.Controls.Basic
import org.kde.kirigami as Kirigami

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    function open(app) { nakar.apps.launch(app); nakar.launcherOpen = false }
    Rectangle {
        // next to the neutral dock button; with a theme dock, which may place it anywhere, in the center
        x: root.nakar.theme.data.views?.dock ? Math.round((parent.width - width) / 2) : 16
        anchors { bottom: parent.bottom; bottomMargin: 16 }
        width: Math.min(560, parent.width - 32); height: Math.min(600, parent.height - 32)
        radius: root.nakar.theme.radius * 1.5
        color: root.c.surface; border.color: root.c.line
        MouseArea { anchors.fill: parent }
        TextField {
            id: query
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 20 }
            height: 38; focus: true; leftPadding: 12
            placeholderText: qsTr("Search apps")
            color: root.c.text; placeholderTextColor: root.c.muted
            font { family: root.nakar.theme.font; pixelSize: 14 }
            background: Rectangle { radius: root.nakar.theme.radius; color: root.c.raised; border.color: root.c.accent }
            Component.onCompleted: forceActiveFocus()
            onAccepted: if (grid.currentItem) root.open(grid.model[grid.currentIndex])
            Keys.onUpPressed: grid.moveCurrentIndexUp()
            Keys.onDownPressed: grid.moveCurrentIndexDown()
        }
        GridView {
            id: grid
            anchors { left: parent.left; right: parent.right; top: query.bottom; bottom: parent.bottom; margins: 16 }
            clip: true; cellWidth: width / 5; cellHeight: 96
            model: root.nakar.apps.search(query.text)
            delegate: Rectangle {
                id: app
                required property var modelData
                required property int index
                width: grid.cellWidth; height: grid.cellHeight; radius: root.nakar.theme.radius
                color: hover.containsMouse || GridView.isCurrentItem ? root.c.raised : "transparent"
                Kirigami.Icon { y: 12; anchors.horizontalCenter: parent.horizontalCenter; width: 36; height: 36; source: app.modelData.icon }
                Text {
                    y: 54; width: parent.width - 8; x: 4
                    text: app.modelData.name; textFormat: Text.PlainText
                    wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter
                    color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 11 }
                }
                MouseArea { id: hover; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.open(app.modelData) }
            }
        }
    }
}
