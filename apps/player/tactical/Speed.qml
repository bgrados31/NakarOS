import QtQuick
import Nakar.Parts

// The playback speed, a small box at the end of the transport with the diamonds' edge: "1×", teal when it
// is not the normal one. Click: faster (after 2× back to 0.75×), right click: slower, the wheel too.
// The tone stays (Qt keeps the pitch). Keys: ] faster, [ slower, = normal.
Item {
    id: root
    required property var win
    property var hintTo: null   // the row whose line under it says what the hovered button does
    readonly property real rate: win.speed
    readonly property bool odd: Math.abs(rate - 1) > 0.01
    readonly property bool hot: mouse.containsMouse
    property string tip: qsTr("Speed %1 · click faster, right-click slower ( [ ] , = normal)").arg(label.text).toUpperCase()
    width: label.implicitWidth + 18; height: 28

    Rectangle {
        anchors.fill: parent
        color: root.hot ? Theme.fade(Theme.teal, 0.22) : Theme.navA(0.55)
        radius: Theme.radius
        border.width: 2
        border.color: root.hot || root.odd ? Theme.teal : Theme.creamA(0.6)
    }
    Text {
        id: label
        anchors.centerIn: parent
        text: root.win.speedText(root.rate)
        font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold
        color: root.hot ? Theme.white : root.odd ? Theme.teal : Theme.cream
    }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        cursorShape: Qt.PointingHandCursor
        onContainsMouseChanged: if (root.hintTo) root.hintTo.hint = containsMouse ? root.tip : ""
        onClicked: (ev) => root.win.stepSpeed(ev.button === Qt.RightButton ? -1 : 1, true)
        onWheel: (ev) => root.win.stepSpeed(ev.angleDelta.y > 0 ? 1 : -1, false)
    }
}
