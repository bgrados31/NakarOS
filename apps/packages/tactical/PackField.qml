import QtQuick
import Nakar.Parts

// Single-line field on the dark well; teal border while focused, optional fixed suffix.
Rectangle {
    id: fld
    property alias text: input.text
    property alias input: input
    property string hint: ""
    property string suffix: ""
    property bool warn: false
    signal accepted()
    signal cancelled()
    function focusAll() { input.forceActiveFocus(); input.selectAll(); }

    implicitHeight: 36
    color: Theme.ink
    border.width: 1
    border.color: warn ? Theme.red : input.activeFocus ? Theme.teal : Theme.creamA(0.14)
    Behavior on border.color { ColorAnimation { duration: 120 } }

    HoverHandler { cursorShape: Qt.IBeamCursor }
    TapHandler { onTapped: input.forceActiveFocus() }
    TextInput {
        id: input
        anchors.left: parent.left; anchors.leftMargin: 10
        anchors.right: sfx.left; anchors.rightMargin: fld.suffix ? 8 : 0
        anchors.verticalCenter: parent.verticalCenter
        clip: true; selectByMouse: true; activeFocusOnTab: true
        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
        font.family: Theme.ui; font.pixelSize: 14
        autoScroll: activeFocus
        onActiveFocusChanged: if (!activeFocus) cursorPosition = 0
        onTextChanged: if (!activeFocus) cursorPosition = 0
        onAccepted: fld.accepted()
        Keys.onEscapePressed: fld.cancelled()
        Text {
            visible: input.text === "" && !input.preeditText && !input.activeFocus
            anchors.fill: parent; elide: Text.ElideRight
            text: fld.hint; color: Theme.creamA(0.35); font: input.font
        }
    }
    Text {
        id: sfx
        anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter
        text: fld.suffix; color: Theme.creamA(0.5); font: input.font
    }
}
