import QtQuick
import QtQuick.Shapes

// Card for a file: its image over its kind's color, name, and a detail underneath.
Item {
    id: tile
    property string title: ""
    property string detail: ""
    property bool detailRing: false      // the detail is preceded by the theme ring
    property bool detailGold: false
    property url picture
    property bool square: false          // cover art: cropped to a square
    property string fallback: ""         // icon if there is no image
    property string badge: ""            // small icon at the top left
    property color high: Theme.tile
    property color low: Theme.tileLow
    property color tint: Theme.violet
    readonly property bool hovered: mouse.containsMouse
    signal clicked()
    Rectangle {
        anchors.fill: parent; radius: Theme.radius
        gradient: Gradient { GradientStop { position: 0; color: tile.high } GradientStop { position: 1; color: tile.low } }
    }
    Shape {
        visible: Theme.angular
        anchors.fill: parent; clip: true
        ShapePath { strokeWidth: -1; fillColor: Theme.lineA(0.035); PathSvg { path: "M" + tile.width * 0.1 + " 0 H" + tile.width * 0.3 + " L" + tile.width * 0.12 + " " + tile.height + " H0 V" + tile.height * 0.6 + " Z" } }
    }
    Item {
        id: frame
        readonly property real side: Math.max(20, tile.height - 62)
        anchors.horizontalCenter: parent.horizontalCenter
        y: 12; width: tile.square ? side : parent.width - 48; height: side
        scale: tile.hovered ? 1.05 : 1
        Behavior on scale { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        Image {
            id: pic
            anchors.fill: parent
            source: tile.picture; sourceSize.width: 480; asynchronous: true
            fillMode: tile.square ? Image.PreserveAspectCrop : Image.PreserveAspectFit
        }
        VIcon { anchors.centerIn: parent; visible: tile.fallback !== "" && pic.status !== Image.Ready; name: tile.fallback; size: Math.max(12, parent.height * 0.4); color: Theme.fade(tile.tint, 0.6) }
        Rectangle {
            visible: tile.square || pic.status === Image.Ready
            anchors.centerIn: parent
            width: tile.square ? parent.width : pic.paintedWidth; height: tile.square ? parent.height : pic.paintedHeight
            color: "transparent"; border.width: 1; border.color: Theme.lineA(0.25)
        }
    }
    Rectangle {
        visible: tile.badge !== ""
        x: 10; y: 10; width: 20; height: 20; color: Theme.navA(0.7); radius: Theme.angular ? 0 : 10
        VIcon { anchors.centerIn: parent; name: tile.badge || "play"; size: 9; color: Theme.cream }
    }
    Rectangle {
        anchors.bottom: parent.bottom; width: parent.width; height: 38; bottomLeftRadius: Theme.radius; bottomRightRadius: Theme.radius
        color: Theme.dark ? Qt.rgba(0, 0, 0, 0.2) : Theme.fade(Theme.panel, 0.6)
        Text {
            x: 16; anchors.verticalCenter: parent.verticalCenter
            visible: width >= 40
            width: parent.width - (info.visible ? info.width + 14 : 0) - 34; elide: Text.ElideRight
            text: tile.title; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium
        }
        Row {
            id: info
            visible: tile.detail !== "" && tile.width >= 110
            anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter
            spacing: 6
            RingIcon { visible: tile.detailRing; anchors.verticalCenter: parent.verticalCenter }
            Text {
                text: tile.detail; anchors.verticalCenter: parent.verticalCenter
                color: tile.detailGold ? Theme.gold : tile.detailRing ? Theme.cream : Theme.creamA(0.6)
                font.family: Theme.ui; font.pixelSize: tile.detailRing ? 15 : 10; font.weight: tile.detailRing ? Font.DemiBold : Font.Bold
                font.letterSpacing: tile.detailRing ? 0 : 1
            }
        }
    }
    Rectangle {
        anchors.fill: parent; color: "transparent"; radius: Theme.radius
        border.width: tile.hovered ? 2 : 1
        border.color: tile.hovered ? Theme.teal : Theme.lineA(0.12)
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tile.clicked() }
}
