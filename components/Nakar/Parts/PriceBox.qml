import QtQuick

// The light plate showing what is about to happen and where it goes. While working, shows progress and allows cancelling.
Rectangle {
    id: box
    property string title: ""
    property string line: ""
    property bool busy: false
    property string word: ""
    property real level: 0               // 0…1
    signal clicked()
    signal cancelled()
    implicitHeight: 64; radius: Theme.radius
    opacity: enabled || busy ? 1 : 0.45
    color: busy ? Theme.navA(0.6) : mouse.containsMouse && enabled ? Theme.white : Theme.cream
    border.width: busy ? 1 : 0; border.color: Theme.creamA(0.2)
    Behavior on color { ColorAnimation { duration: 140 } }
    Column {
        visible: !box.busy
        anchors.centerIn: parent; spacing: 1
        Title { anchors.horizontalCenter: parent.horizontalCenter; text: box.title; size: 26; color: Theme.nav }
        Text {
            visible: box.line !== ""
            width: box.width - 30; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideMiddle
            text: box.line; color: Theme.fade(Theme.nav, 0.75); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold
        }
    }
    MouseArea { id: mouse; anchors.fill: parent; enabled: !box.busy; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: box.clicked() }
    Item {
        visible: box.busy
        anchors.fill: parent; anchors.margins: 14
        Text { width: parent.width - stop.width - 10; elide: Text.ElideRight; text: box.word + (box.level > 0 ? "  " + qsTr("%1%").arg(Math.floor(box.level * 100)) : "…"); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: Theme.angular ? 1 : 0 }
        TextLink { id: stop; anchors.right: parent.right; text: qsTr("Cancel").toUpperCase(); font.pixelSize: 12; onClicked: box.cancelled() }
        Rectangle {
            anchors.bottom: parent.bottom; width: parent.width; height: 4; color: Theme.creamA(0.15)
            Rectangle { width: parent.width * box.level; height: parent.height; color: Theme.teal; Behavior on width { NumberAnimation { duration: 200 } } }
        }
    }
}
