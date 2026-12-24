import QtQuick
import Nakar.Parts

// The three top islands, as on the desktop: where you are, the sections (content), and, on the right,
// the tools (`tools`) and window buttons. Empty space drags the window.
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
    readonly property real gap: Theme.rim
    readonly property real leftEnd: place.visible ? place.x + place.width : 0
    readonly property real rightStart: side.x
    // the center area without overlapping the sides
    readonly property real middleRoom: Math.max(0, rightStart - leftEnd - 2 * gap)
    signal backClicked()
    signal titleClicked()
    anchors.left: parent.left; anchors.right: parent.right
    height: Theme.under
    z: 50
    MouseArea {
        anchors.fill: parent
        onPressed: bar.win.startSystemMove()
        onDoubleClicked: bar.win.maximized = !bar.win.maximized
    }
    Item {
        id: place
        objectName: "edge"
        x: bar.gap; y: bar.gap; height: 44
        visible: first.children.length > 0 || bar.back || (bar.showTitle && bar.title !== "")
        readonly property real most: center.width > 0 ? Math.max(44, bar.width * 0.3) : Math.max(44, bar.rightStart - 2 * bar.gap)
        width: first.children.length ? spot.implicitWidth + 8 : Math.min(most, spot.implicitWidth + 8)
        Glass { anchors.fill: parent; behind: bar.behind }
        Row {
            id: spot
            x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            Row { id: first; spacing: 2 }
            RoundButton { visible: bar.back; icon: "back"; tip: qsTr("Back"); onClicked: bar.backClicked() }
            Item { visible: !bar.back && bar.icon === "" && (first.width === 0 || first.width > 44); width: 12; height: 1 }
            Item {
                visible: bar.icon !== "" && !bar.back
                width: 40; height: 36
                VIcon { anchors.centerIn: parent; name: bar.icon || "file"; size: 21; color: Theme.accentText }
            }
            Item {
                visible: bar.showTitle && bar.title !== ""
                width: words.width + 16; height: 36
                Column {
                    id: words
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(Math.max(name.implicitWidth, more.visible ? more.implicitWidth : 0), place.most - (bar.back || bar.icon ? 66 : 38))
                    Say { id: name; width: parent.width; text: bar.title; title: true; size: more.visible ? 15 : 18 }
                    Say { id: more; visible: bar.detail !== ""; width: parent.width; text: bar.detail; quiet: true; size: 11.5 }
                }
                MouseArea { anchors.fill: parent; enabled: bar.titleButton; cursorShape: Qt.PointingHandCursor; onClicked: bar.titleClicked() }
            }
        }
    }
    Item {
        id: center
        y: bar.gap; height: 44
        width: childrenRect.width
        // centered in the window while it fits; otherwise, in the gap
        x: Math.round(Math.max(bar.leftEnd + bar.gap, Math.min((bar.width - width) / 2, bar.rightStart - bar.gap - width)))
    }
    Item {
        id: side
        objectName: "edge"
        y: bar.gap; height: 44
        x: bar.width - width - bar.gap
        width: tray.implicitWidth + 8
        Glass { anchors.fill: parent; behind: bar.behind }
        Row {
            id: tray
            x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            Row { id: extra; spacing: 2 }
            Rectangle { visible: extra.width > 0; width: 1; height: 20; anchors.verticalCenter: parent.verticalCenter; color: Theme.creamA(0.14) }
            RoundButton { visible: bar.width >= 520; icon: "minus"; tip: qsTr("Minimize"); iconSize: 17; onClicked: bar.win.minimized = true }
            RoundButton { visible: bar.width >= 420; icon: bar.win.maximized ? "unmax" : "max"; tip: bar.win.maximized ? qsTr("Restore") : qsTr("Maximize"); iconSize: 17; onClicked: bar.win.maximized = !bar.win.maximized }
            RoundButton { icon: "close"; danger: true; tip: qsTr("Close"); iconSize: 18; onClicked: bar.win.quit() }
        }
    }
}
