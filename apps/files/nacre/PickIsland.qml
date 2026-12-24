import QtQuick
import Nakar.Parts
import Nakar.Nacre

// "Open..." and "Save as..." from other apps: name, accepted types, and two buttons, in a bottom island.
Item {
    id: bar
    objectName: "wide"
    required property var app
    property Item behind: null
    readonly property var pick: app.picker
    readonly property bool narrow: width < 560
    visible: pick.active
    height: narrow ? 104 : 58
    function focusName() { field.input.forceActiveFocus(); const i = field.text.lastIndexOf("."); field.input.select(0, i > 0 ? i : field.text.length); }
    Connections { target: bar.pick; function onWantsName() { bar.focusName(); } }
    // when saving, focus the filename once the folder has opened
    Timer { interval: 350; running: bar.pick.mode === "save"; onTriggered: bar.focusName() }
    MouseArea { anchors.fill: parent }
    Glass { anchors.fill: parent; behind: bar.behind; radius: 29 }
    TextField {
        id: field
        visible: bar.pick.mode === "save"
        x: 10; y: 9; width: (bar.narrow ? bar.width : feet.x) - 22; implicitHeight: 40; radius: 20
        hint: qsTr("File name")
        text: bar.pick.name
        onTextChanged: bar.pick.name = text
        Connections { target: bar.pick; function onNameChanged() { if (field.text !== bar.pick.name) field.text = bar.pick.name; } }
        onAccepted: bar.pick.accept()
        onCancelled: bar.app.refocus()
    }
    Column {
        visible: bar.pick.mode !== "save"
        x: 20; y: 10; width: (bar.narrow ? bar.width : feet.x) - 32
        Say { width: parent.width; title: true; size: 15; text: bar.pick.heading }
        Say { width: parent.width; quiet: true; size: 12.5; elide: Text.ElideMiddle; text: bar.pick.summary }
    }
    Row {
        id: feet
        x: bar.width - width - 9; y: bar.narrow ? 55 : 9; spacing: 6
        RoundButton {
            id: kinds
            visible: bar.pick.filters.length > 0
            size: 40; soft: true; icon: "filters"; label: visible ? bar.pick.filters[bar.pick.filter].name : ""
            onClicked: if (bar.pick.filters.length > 1) bar.app.menu.openFrom(kinds, bar.pick.filters.map((f, i) => ({ label: f.name, act: "pickFilter:" + i, on: i === bar.pick.filter })), true)
        }
        RoundButton { size: 40; soft: true; label: qsTr("Cancel"); onClicked: bar.pick.cancel() }
        RoundButton { size: 40; filled: true; label: Theme.phrase(bar.pick.replacing ? qsTr("REPLACE") : bar.pick.word); onClicked: bar.pick.accept() }
    }
}
