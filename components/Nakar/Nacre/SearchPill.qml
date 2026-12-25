import QtQuick
import Nakar.Parts

// Search box that expands from its magnifier icon. `text` is what is typed; Esc clears it and, when empty, closes it.
Item {
    id: pill
    property alias text: input.text
    property string hint: qsTr("Search")
    property bool open: input.activeFocus || input.text !== ""
    property real wide: 220
    signal accepted()
    signal done()                        // keyboard focus returns to the window
    function start() { input.forceActiveFocus(); input.selectAll(); }
    function clear() { input.text = ""; done(); }
    width: open ? wide : 36; height: 36
    clip: true
    Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
    Rectangle { anchors.fill: parent; radius: Theme.r(18); color: Theme.creamA(pill.open ? 0.08 : mouse.containsMouse ? 0.10 : 0); border.width: input.activeFocus ? 1.5 : Theme.angular && pill.open ? 1 : 0; border.color: Theme.angular ? Theme.creamA(input.activeFocus ? 0.7 : 0.14) : Theme.fade(Theme.red, 0.7) }
    VIcon { x: 8; anchors.verticalCenter: parent.verticalCenter; name: "search"; size: 20; color: Theme.cream }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: pill.open ? Qt.IBeamCursor : Qt.PointingHandCursor; onClicked: pill.start() }
    Tip { shown: mouse.containsMouse && !pill.open; text: pill.hint }
    TextInput {
        id: input
        visible: pill.open || activeFocus
        opacity: pill.open ? 1 : 0
        x: 36; width: pill.width - x - (text ? 34 : 12); anchors.verticalCenter: parent.verticalCenter
        clip: true; selectByMouse: true
        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
        font.family: Theme.ui; font.pixelSize: 14; font.weight: 520
        onAccepted: pill.accepted()
        Keys.onEscapePressed: { text = ""; pill.done(); }
        Say { visible: input.text === "" && !input.preeditText; anchors.fill: parent; text: pill.hint; quiet: true }
    }
    RoundButton { visible: input.text !== ""; anchors.right: parent.right; anchors.rightMargin: 4; anchors.verticalCenter: parent.verticalCenter; size: 28; icon: "close"; onClicked: pill.clear() }
}
