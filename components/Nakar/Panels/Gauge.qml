// A wide glass slider that fills up: volume and brightness.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Rectangle {
    id: root
    property string icon: ""
    property real value: 0
    property bool off: false
    property bool more: false
    signal sets(real v)
    signal touches()
    signal opens()
    height: 48; radius: 24; color: Theme.creamA(.10); clip: true
    property real hand: -1
    readonly property real seen: hand >= 0 ? hand : value
    Rectangle { width: Math.max(48, parent.width * root.seen); height: 48; radius: 24; color: Theme.dark ? Theme.creamA(.30) : Theme.panel; opacity: root.off ? .4 : .88 }
    MouseArea {
        anchors.fill: parent; preventStealing: true; cursorShape: Qt.PointingHandCursor
        function puts(e) { root.hand = Math.max(0, Math.min(1, e.x / width)); root.sets(root.hand) }
        onPressed: e => puts(e)
        onPositionChanged: e => puts(e)
        onReleased: loose.restart()
        onWheel: e => root.sets(root.value + Math.sign(e.angleDelta.y) * .05)
    }
    Timer { id: loose; interval: 400; onTriggered: root.hand = -1 }     // what the computer reports arrives slightly later
    VIcon {
        x: 13; anchors.verticalCenter: parent.verticalCenter; size: 22; name: root.icon; color: Theme.cream
        MouseArea { anchors { fill: parent; margins: -10 } onClicked: root.touches() }
    }
    Say { anchors { right: parent.right; rightMargin: root.more ? 46 : 18; verticalCenter: parent.verticalCenter } text: qsTr("%1%").arg(Math.round(root.seen * 100)) }
    RoundButton { visible: root.more; anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter } size: 36; iconSize: 17; icon: "forward"; tip: qsTr("Options"); onClicked: root.opens() }
}
