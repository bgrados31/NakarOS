// A control center page: title, back button, and if needed, a toggle.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    property var nakar
    property string title: ""
    property bool toggler: false
    property bool lit: false
    signal returns()
    function back() { returns() }
    signal changes(bool on)
    spacing: 10
    Item {
        width: parent.width; height: 38
        RoundButton { size: 38; icon: "back"; tip: qsTr("Back"); onClicked: root.back() }
        Say { x: 46; anchors.verticalCenter: parent.verticalCenter; title: true; size: 20; text: root.title }
        Toggler { visible: root.toggler; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } worn: root.lit; onChanges: on => root.changes(on) }
    }
}
