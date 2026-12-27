import QtQuick

// Single-line input field. `hint` shows when empty; `suffix` is pinned at the end and cannot be edited.
// `room` is what a button placed inside, at the end, takes: the text stops before it.
Rectangle {
    id: root
    property alias text: input.text
    property alias input: input
    property string hint: ""
    property string suffix: ""
    property string icon: ""
    property real room: 0
    signal accepted()
    signal cancelled()
    function focusAll() { input.forceActiveFocus(); input.selectAll(); }
    implicitHeight: Theme.angular ? 36 : 42
    // The curve of the buttons next to it. While typing, the accent color, two whole pixels wide and inside the box: nothing cuts it or blurs it
    radius: Theme.angular ? 0 : Math.min(height / 2, 21); color: Theme.angular ? Theme.navA(0.6) : input.activeFocus ? Theme.fade(Theme.panel, 0.7) : Theme.creamA(0.06)
    border.width: Theme.angular ? 1 : input.activeFocus ? 2 : 1; border.color: Theme.angular ? (input.activeFocus ? Theme.teal : Theme.creamA(0.25)) : input.activeFocus ? Theme.red : Theme.creamA(0.12)
    Behavior on color { enabled: !Theme.plain; ColorAnimation { duration: 120 } }
    // the whole box is the field, not only its line of text
    HoverHandler { cursorShape: Qt.IBeamCursor }
    TapHandler { onTapped: input.forceActiveFocus() }
    VIcon { id: sign; visible: root.icon !== ""; x: Theme.angular ? 12 : 15; anchors.verticalCenter: parent.verticalCenter; name: root.icon || "search"; size: 14; color: Theme.creamA(0.6) }
    TextInput {
        id: input
        anchors.left: parent.left; anchors.leftMargin: sign.visible ? 38 : Theme.angular ? 12 : 16; anchors.right: tail.left; anchors.rightMargin: (root.suffix ? 8 : Theme.angular ? 0 : 4) + root.room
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
