import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// The three top islands, as on the desktop: where you are, the sections (content), and, on the right,
// the tools (`tools`) and window buttons. Empty space drags the window.
// In angular themes, one bar from side to side: the plate with the name of the app, where you are, and the same on the right.
Item {
    id: bar
    default property alias middle: center.data
    property alias tools: extra.data
    property alias lead: first.data      // in the left island, instead of the name: a path, back, and forward
    required property var win
    property Item behind: null
    property string title: ""
    property string detail: ""
    property string icon: ""
    property bool back: false
    property bool showTitle: true
    property bool titleButton: false     // the name is clickable (and opens something)
    readonly property bool cut: Theme.angular
    readonly property string brand: win.title.split(/ [·—] /).pop().toUpperCase()
    readonly property bool astray: title !== "" && !brand.includes(title.toUpperCase())      // somewhere else than the first page
    readonly property real gap: cut ? 0 : Theme.rim
    readonly property bool carried: win.carried === true     // its buttons are in the bar of the desktop
    readonly property real leftEnd: place.visible ? place.x + place.width : cut ? plate.width : 0
    readonly property real rightStart: side.visible ? side.x : width - (cut ? 6 : gap)
    // the center area without overlapping the sides
    readonly property real middleRoom: Math.max(0, rightStart - leftEnd - 2 * (cut ? 12 : gap))
    signal backClicked()
    signal titleClicked()
    anchors.left: parent.left; anchors.right: parent.right
    height: Theme.under
    z: 50
    Rectangle { visible: bar.cut; width: parent.width; height: 40; color: Theme.navA(0.8); Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.08) } }
    MouseArea {
        anchors.fill: parent
        onPressed: bar.win.startSystemMove()
        onDoubleClicked: bar.win.maximized = !bar.win.maximized
    }
    Item {
        id: plate
        visible: bar.cut
        readonly property bool worded: bar.width >= 560
        width: worded ? called.implicitWidth + 82 : 62; height: 40
        Shape { anchors.fill: parent; ShapePath { strokeWidth: -1; fillColor: Theme.red; PathSvg { path: "M0 0 H" + plate.width + " L" + (plate.width - 20) + " 40 H0 Z" } } }
        VIcon { x: plate.worded ? 20 : 12; anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: 22; color: Theme.nav }
        Text { id: called; visible: plate.worded; x: 52; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 2; text: bar.brand; color: Theme.redText; font.family: Theme.display; font.pixelSize: 34 }
    }
    Item {
        id: place
        objectName: "edge"
        x: bar.cut ? plate.width + 2 : bar.gap; y: bar.gap; height: bar.cut ? 40 : 44
        visible: bar.cut ? bar.back || bar.showTitle && bar.astray : first.children.length > 0 || bar.back || (bar.showTitle && bar.title !== "")
        readonly property real most: center.width > 0 ? Math.max(44, bar.width * 0.3) : Math.max(44, bar.rightStart - 2 * bar.gap)
        width: first.children.length && !bar.cut ? spot.implicitWidth + 8 : Math.min(most, spot.implicitWidth + 8)
        Glass { visible: !bar.cut; anchors.fill: parent; behind: bar.behind }
        Row {
            id: spot
            x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            Row { id: first; visible: !bar.cut; spacing: 2 }
            RoundButton { visible: bar.back; icon: "back"; tip: qsTr("Back"); onClicked: bar.backClicked() }
            Item { visible: !bar.cut && !bar.back && bar.icon === "" && (first.width === 0 || first.width > 44); width: 12; height: 1 }
            Item {
                visible: bar.icon !== "" && !bar.back && !bar.cut
                width: 40; height: 36
                VIcon { anchors.centerIn: parent; name: bar.icon || "file"; size: 21; color: Theme.accentText }
            }
            Item {
                visible: bar.showTitle && bar.title !== "" && (!bar.cut || bar.astray)
                width: words.width + 16; height: 36
                Column {
                    id: words
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(Math.max(name.implicitWidth, more.visible ? more.implicitWidth : 0), place.most - (bar.back || bar.icon ? 66 : 38))
                    Say { id: name; width: parent.width; text: bar.cut ? bar.title.toUpperCase() : bar.title; title: !bar.cut; size: bar.cut ? 12 : more.visible ? 15 : 18; font.letterSpacing: bar.cut ? 1 : 0 }
                    Say { id: more; visible: bar.detail !== "" && !bar.cut; width: parent.width; text: bar.detail; quiet: true; size: 11.5 }
                }
                MouseArea { anchors.fill: parent; enabled: bar.titleButton; cursorShape: Qt.PointingHandCursor; onClicked: bar.titleClicked() }
            }
        }
    }
    Item {
        id: center
        y: bar.cut ? -2 : bar.gap; height: 44
        width: childrenRect.width
        // centered in the window while it fits; otherwise, in the gap
        x: Math.round(Math.max(bar.leftEnd + (bar.cut ? 12 : bar.gap), Math.min((bar.width - width) / 2, bar.rightStart - (bar.cut ? 12 : bar.gap) - width)))
    }
    Item {
        id: side
        objectName: "edge"
        y: bar.gap; height: bar.cut ? 40 : 44
        x: bar.width - width - (bar.cut ? 6 : bar.gap)
        width: tray.implicitWidth + 8; visible: tray.implicitWidth > 0
        Glass { visible: !bar.cut; anchors.fill: parent; behind: bar.behind }
        Row {
            id: tray
            x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            Row { id: extra; spacing: 2 }
            Rectangle { visible: extra.width > 0 && !bar.carried; width: 1; height: 20; anchors.verticalCenter: parent.verticalCenter; color: Theme.creamA(0.14) }
            RoundButton { visible: !bar.carried && bar.width >= 520; icon: "minus"; tip: qsTr("Minimize"); iconSize: 17; onClicked: bar.win.minimized = true }
            RoundButton { visible: !bar.carried && bar.width >= 420; icon: bar.win.maximized ? "unmax" : "max"; tip: bar.win.maximized ? qsTr("Restore") : qsTr("Maximize"); iconSize: 17; onClicked: bar.win.maximized = !bar.win.maximized }
            RoundButton { visible: !bar.carried; icon: "close"; danger: true; tip: qsTr("Close"); iconSize: 18; onClicked: bar.win.quit() }
        }
    }
}
