import QtQuick
import Nakar.Parts
import ".."

// "Open..." and "Save as..." strip: filename, accepted types for the calling app, and the two buttons.
Rectangle {
    id: bar
    required property var app
    readonly property var pick: app.picker
    readonly property bool narrow: width < 620
    visible: pick.active
    height: !visible ? 0 : narrow ? 92 : 54
    color: Theme.nav
    function focusName() { field.input.forceActiveFocus(); const i = field.text.lastIndexOf("."); field.input.select(0, i > 0 ? i : field.text.length); }
    Connections { target: bar.pick; function onWantsName() { bar.focusName(); } }
    // when saving, focus the filename once the folder has opened
    Timer { interval: 350; running: bar.pick.mode === "save"; onTriggered: bar.focusName() }
    Rectangle { width: parent.width; height: 1; color: Theme.creamA(0.08) }
    Title { id: what; x: 16; y: (54 - height) / 2; width: Math.min(implicitWidth, bar.width * 0.3); text: bar.pick.heading.toUpperCase(); size: 26; color: Theme.cream; visible: !bar.narrow }
    TextField {
        id: field
        visible: bar.pick.mode === "save"
        anchors.left: what.visible ? what.right : parent.left; anchors.leftMargin: 16; anchors.right: bar.narrow ? parent.right : feet.left; anchors.rightMargin: 12; y: 9
        hint: qsTr("File name")
        text: bar.pick.name
        onTextChanged: bar.pick.name = text
        Connections { target: bar.pick; function onNameChanged() { if (field.text !== bar.pick.name) field.text = bar.pick.name; } }
        onAccepted: bar.pick.accept()
        onCancelled: bar.app.refocus()
    }
    Text {
        visible: bar.pick.mode !== "save"
        anchors.left: field.left; anchors.right: field.right; y: 18; elide: Text.ElideMiddle
        text: bar.pick.summary; color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 14
    }
    Row {
        id: feet
        anchors.right: parent.right; anchors.rightMargin: 12; y: bar.narrow ? 50 : 10; spacing: 8
        BarButton {
            visible: bar.pick.filters.length > 0
            anchors.verticalCenter: parent.verticalCenter
            icon: "file"; drop: bar.pick.filters.length > 1; label: visible ? bar.pick.filters[bar.pick.filter].name : ""
            onActivated: from => { if (drop) bar.app.menu.openFrom(from, bar.pick.filters.map((f, i) => ({ label: f.name, act: "pickFilter:" + i, on: i === bar.pick.filter }))); }
        }
        TextButton { text: qsTr("Cancel"); onClicked: bar.pick.cancel() }
        TextButton { text: bar.pick.replacing ? qsTr("Replace") : bar.pick.word; filled: true; onClicked: bar.pick.accept() }
    }
}
