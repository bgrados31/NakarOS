import QtQuick
import Nakar.Parts

// A setting toggled on or off: its label, a one-line explanation if needed, and the switch.
Item {
    id: row
    property string text: ""
    property string hint: ""
    property bool on: false
    signal toggled()
    width: parent ? parent.width : 0; implicitHeight: Math.max(48, words.implicitHeight + 14)
    opacity: enabled ? 1 : 0.4
    Accessible.role: Accessible.CheckBox; Accessible.name: text
    Rectangle { anchors.fill: parent; radius: Theme.r(12); color: Theme.creamA(mouse.containsMouse && row.enabled ? 0.05 : 0) }
    Column {
        id: words
        x: 10; width: parent.width - 72; anchors.verticalCenter: parent.verticalCenter; spacing: 1
        Say { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 2; size: 13.5; strong: 580; text: row.text }
        Say { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 3; quiet: true; size: 12; text: row.hint }
    }
    Switch { anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } on: row.on; activeFocusOnTab: false; opacity: 1; Accessible.ignored: true }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: row.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: row.toggled() }
}
