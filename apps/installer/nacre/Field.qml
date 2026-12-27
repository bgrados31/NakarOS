// Where one writes. With `secret`, each letter is a small pearl until the eye is pressed; `more` goes at the end, inside.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Rectangle {
    id: field
    property alias text: input.text
    property alias input: input
    property string hint: ""
    property string icon: ""
    property string name: hint
    property bool secret: false
    property bool eye: secret            // it can be looked at
    property bool seen: false
    property bool caps: false            // written in capitals without Shift: worth a word
    default property alias more: tail.data
    signal typed(string text)
    signal accepted()
    signal cancelled()
    function start() { input.forceActiveFocus(); input.cursorPosition = input.text.length; }
    function shake() { if (!Theme.plain) trembling.restart(); }
    implicitHeight: 52; radius: height / 2; color: Ink.well
    border { width: 1; color: input.activeFocus ? "#bfeef7f5" : over.hovered ? "#66d6f0f0" : Ink.line }
    Behavior on border.color { enabled: !Theme.plain; ColorAnimation { duration: 160 } }
    Rectangle { visible: input.activeFocus; anchors { fill: parent; margins: -4 } radius: height / 2; color: "transparent"; border { width: 4; color: "#1fbee8e8" } }
    transform: Translate { id: push }
    SequentialAnimation {
        id: trembling
        NumberAnimation { target: push; property: "x"; to: -9; duration: 80 }
        NumberAnimation { target: push; property: "x"; to: 7; duration: 100 }
        NumberAnimation { target: push; property: "x"; to: -4; duration: 100 }
        NumberAnimation { target: push; property: "x"; to: 0; duration: 110 }
    }
    HoverHandler { id: over; cursorShape: Qt.IBeamCursor }
    TapHandler { onTapped: input.forceActiveFocus() }
    VIcon { id: sign; visible: field.icon !== ""; x: 20; anchors.verticalCenter: parent.verticalCenter; name: field.icon || "search"; size: 18; color: Ink.dim }
    readonly property bool pearls: secret && !seen
    TextInput {
        id: input
        anchors { left: parent.left; leftMargin: sign.visible ? 50 : 22; right: tail.left; rightMargin: 10; verticalCenter: parent.verticalCenter }
        clip: true; selectByMouse: true; activeFocusOnTab: true
        color: field.pearls ? "transparent" : Ink.foam; selectionColor: field.pearls ? "transparent" : Ink.red; selectedTextColor: Ink.deep
        echoMode: field.pearls ? TextInput.Password : TextInput.Normal
        font { family: Theme.ui; pixelSize: 16; weight: Font.Medium }
        cursorDelegate: Rectangle { width: 2; radius: 1; color: Ink.foam; visible: input.activeFocus && !field.pearls && beat.on }
        Accessible.name: field.name; Accessible.passwordEdit: field.secret
        onTextEdited: field.typed(text)
        onAccepted: field.accepted()
        Keys.onEscapePressed: field.cancelled()
        Keys.onPressed: e => { if (field.secret) { if (e.key === Qt.Key_CapsLock) field.caps = false; else if (/^[a-z]$/i.test(e.text)) field.caps = e.text !== e.text.toLowerCase() && !(e.modifiers & Qt.ShiftModifier); } e.accepted = false; }
        Text { visible: input.text === "" && !input.preeditText; anchors.fill: parent; elide: Text.ElideRight; text: field.hint; color: Ink.dim; font: input.font }
    }
    Timer { id: beat; property bool on: true; interval: 550; repeat: true; running: input.activeFocus && !Theme.plain; onTriggered: on = !on; onRunningChanged: on = true }
    Row {
        id: beads
        visible: field.pearls
        x: input.x; width: input.width; height: parent.height; clip: true
        spacing: Math.min(6, (width - 20) / Math.max(1, input.text.length) - 13)
        Repeater {
            model: field.pearls ? input.text.length : 0
            Rectangle {
                id: bead
                anchors.verticalCenter: parent.verticalCenter; width: 13; height: 13; radius: 7
                gradient: Gradient { GradientStop { position: 0; color: "white" } GradientStop { position: 0.45; color: "#ffe1d3" } GradientStop { position: 0.75; color: "#d6c8f6" } GradientStop { position: 1; color: "#8ed4cb" } }
                Component.onCompleted: if (!Theme.plain) fall.start()
                ParallelAnimation {
                    id: fall
                    NumberAnimation { target: bead; property: "scale"; from: 0.4; to: 1; duration: 240; easing.type: Easing.OutBack }
                    NumberAnimation { target: bead; property: "opacity"; from: 0; to: 1; duration: 140 }
                }
            }
        }
        Rectangle { visible: input.activeFocus && beat.on; anchors.verticalCenter: parent.verticalCenter; width: 2; height: 22; radius: 1; color: Ink.foam }
    }
    Row {
        id: tail
        anchors { right: parent.right; rightMargin: children.length > 1 || look.visible ? 5 : 12; verticalCenter: parent.verticalCenter } spacing: 4
        Tap { id: look; visible: field.eye; bare: true; width: 42; height: 42; radius: 21; name: qsTr("Show password"); VIcon { anchors.centerIn: parent; name: "eye"; size: 20; color: field.seen ? Ink.foam : Ink.dim } onClicked: { field.seen = !field.seen; field.start(); } }
    }
}
