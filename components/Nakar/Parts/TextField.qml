import QtQuick

// Single-line input field. `hint` shows when empty; `suffix` is pinned at the end and cannot be edited.
Rectangle {
    id: root
    property alias text: input.text
    property alias input: input
    property string hint: ""
    property string suffix: ""
    property string icon: ""
    signal accepted()
    signal cancelled()
    function focusAll() { input.forceActiveFocus(); input.selectAll(); }
    implicitHeight: Theme.angular ? 36 : 42
    radius: Theme.angular ? 0 : 14; color: Theme.angular ? Theme.navA(0.6) : Theme.creamA(0.06)
    border.width: Theme.angular || input.activeFocus ? 1 : 0; border.color: input.activeFocus ? Theme.teal : Theme.creamA(0.25)
    // the whole box is the field, not only its line of text
    HoverHandler { cursorShape: Qt.IBeamCursor }
    TapHandler { onTapped: input.forceActiveFocus() }
    VIcon { id: sign; visible: root.icon !== ""; x: 12; anchors.verticalCenter: parent.verticalCenter; name: root.icon || "search"; size: 14; color: Theme.creamA(0.6) }
    TextInput {
        id: input
        anchors.left: parent.left; anchors.leftMargin: sign.visible ? 34 : 12; anchors.right: tail.left; anchors.rightMargin: root.suffix ? 8 : 0
        anchors.verticalCenter: parent.verticalCenter
        clip: true; selectByMouse: true; activeFocusOnTab: true
        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
        font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Medium
        onAccepted: root.accepted()
        Keys.onEscapePressed: root.cancelled()
        Text { visible: input.text === "" && !input.preeditText; anchors.fill: parent; elide: Text.ElideRight; text: root.hint; color: Theme.creamA(0.45); font: input.font }
    }
    Text { id: tail; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; text: root.suffix; color: Theme.creamA(0.5); font: input.font }
}
