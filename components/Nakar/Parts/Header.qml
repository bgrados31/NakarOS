import QtQuick
import QtQuick.Shapes

// Top bar of an application: plaque with its name, back arrow, current location, and window buttons.
// When the window narrows, the breadcrumb yields first, then the count and name. Close and back never do.
Item {
    id: head
    required property var win            // the AppWindow, for its buttons
    property string title: ""
    property string trail: ""            // "FOLDER / OTHER" or "▸ HOME"
    property string count: ""
    property bool back: false            // there is a page to go back to
    property bool canFull: false
    // the center slot, where the app can place its tabs
    readonly property real freeX: plate.visible ? plate.width + 2 : 8
    readonly property real freeWidth: Math.max(0, buttons.x - freeX - 8)
    signal backClicked()
    signal fullClicked()
    signal closeClicked()
    height: 40
    readonly property bool compact: width < 480
    readonly property bool tight: width < 200
    readonly property real room: width - buttons.width - (tight ? 4 : 16)
    readonly property bool showBack: back && room >= 26
    readonly property color onScene: Theme.creamA(0.85)

    TextMetrics { id: nameSize; font: name.font; text: head.title }
    Shape {
        visible: Theme.angular && row.textW >= 40
        x: plate.visible ? plate.width - 22 : 0; height: parent.height
        width: Math.min(row.width + 70, head.room - x + 10)
        ShapePath { strokeWidth: -1; fillColor: Theme.navA(0.55); PathSvg { readonly property real w: Math.min(row.width + 70, head.room + 10); path: "M0 0 H" + w + " L" + (w - 16) + " 40 H0 Z" } }
    }
    Item {
        id: plate
        visible: width >= 56
        readonly property real full: Math.ceil(nameSize.advanceWidth) + (Theme.angular && !head.compact ? 116 : 78)
        readonly property real most: head.room - (head.showBack ? 36 : 0)
        width: Math.min(most >= full ? full : 66, most); height: parent.height
        Shape {
            visible: Theme.angular
            anchors.fill: parent
            ShapePath { strokeWidth: -1; fillColor: Theme.red; PathSvg { path: "M0 0 H" + plate.width + " L" + (plate.width - 20) + " 40 H0 Z" } }
        }
        Rectangle { visible: !Theme.angular; x: 8; y: 6; width: parent.width - 12; height: 30; radius: Math.min(15, Theme.radius + 1); color: Theme.red }
        Row {
            x: Theme.angular ? 22 : 20; anchors.verticalCenter: parent.verticalCenter; spacing: 10
            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: Theme.angular ? 22 : 16; color: Theme.angular ? Theme.nav : Theme.redText }
            Text {
                id: name
                visible: plate.width >= plate.full
                anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: Theme.angular ? 2 : 0
                text: head.title; color: Theme.redText; font.family: Theme.display
                font.pixelSize: Theme.angular ? (head.compact ? 28 : 34) : 15; font.weight: Theme.angular ? Font.Normal : Font.Bold
            }
        }
    }
    Row {
        id: row
        x: plate.visible ? plate.width + 4 : head.tight ? 8 : 14; anchors.verticalCenter: parent.verticalCenter; spacing: 10
        readonly property real avail: head.room - x - 20
        readonly property bool showCount: head.count !== "" && avail >= 200
        readonly property real textW: head.trail === "" ? 0 : avail - (head.showBack ? 28 : 0) - 11 - (showCount ? number.implicitWidth + 10 : 0)
        Item {
            visible: head.showBack
            width: 18; height: 18; anchors.verticalCenter: parent.verticalCenter
            Shape {
                anchors.fill: parent
                ShapePath {
                    strokeWidth: 2; strokeColor: backMouse.containsMouse ? Theme.white : head.onScene; fillColor: "transparent"
                    capStyle: ShapePath.FlatCap; joinStyle: ShapePath.MiterJoin
                    PathSvg { path: "M16 9 H3 M9 3 L3 9 L9 15" }
                }
            }
            MouseArea { id: backMouse; anchors.fill: parent; anchors.margins: -8; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: head.backClicked() }
        }
        Rectangle { visible: row.textW >= 40; width: 1; height: 14; color: Theme.lineA(0.45); anchors.verticalCenter: parent.verticalCenter }
        Text {
            visible: row.textW >= 40
            width: Math.min(implicitWidth, row.textW); elide: Text.ElideLeft
            anchors.verticalCenter: parent.verticalCenter
            text: head.trail; color: head.onScene; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: Theme.angular ? 1 : 0.2
        }
        Text {
            id: number
            visible: row.showCount
            anchors.verticalCenter: parent.verticalCenter
            text: head.count; color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 1
        }
    }
    WindowButtons {
        id: buttons
        anchors.right: parent.right; anchors.rightMargin: head.tight ? 2 : 10; anchors.verticalCenter: parent.verticalCenter
        win: head.win; room: head.width; canFull: head.canFull
        onFullClicked: head.fullClicked(); onCloseClicked: head.closeClicked()
    }
}
