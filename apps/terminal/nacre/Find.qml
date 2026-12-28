import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Search in what is written, the lines above included. Enter goes to the one before, as what is looked for is usually above.
Item {
    id: find
    required property var app
    property Item behind: null
    property int total: 0
    property bool none: false
    visible: false
    width: row.width + 8; height: 44
    function start() { visible = true; input.forceActiveFocus(); input.selectAll(); if (input.text) count() }
    function close() { visible = false; app.here?.unmark(); app.here?.take() }
    function safe() { return input.text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") }
    function count() { total = input.text ? (app.here.text().match(new RegExp(safe(), "gi")) ?? []).length : 0; none = input.text !== "" && !total }
    function step(up) { if (input.text) app.here.seek("(?i)" + safe(), up) }
    Glass { anchors.fill: parent; behind: find.behind; tint: .86 }
    Row {
        id: row
        x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        VIcon { width: 36; height: 20; fillMode: Image.PreserveAspectFit; anchors.verticalCenter: parent.verticalCenter; name: "search"; size: 18; color: Theme.muted }
        TextInput {
            id: input
            width: Math.min(220, find.app.width - 260); anchors.verticalCenter: parent.verticalCenter; clip: true; selectByMouse: true
            color: find.none ? Theme.danger : Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font { family: Theme.ui; pixelSize: 14; weight: 520 }
            onTextEdited: { find.count(); find.app.here?.unmark(); find.step(true) }
            Keys.onReturnPressed: ev => find.step(!(ev.modifiers & Qt.ShiftModifier))
            Keys.onUpPressed: find.step(true)
            Keys.onDownPressed: find.step(false)
            Keys.onEscapePressed: find.close()
            Say { visible: input.text === "" && !input.preeditText; quiet: true; text: qsTr("Search") }
        }
        Say { width: 44; horizontalAlignment: Text.AlignRight; rightPadding: 6; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12.5; text: input.text === "" ? "" : find.total }
        RoundButton { icon: "up"; tip: qsTr("Previous"); enabled: find.total > 0; onClicked: find.step(true) }
        RoundButton { icon: "chev"; tip: qsTr("Next"); enabled: find.total > 0; onClicked: find.step(false) }
        RoundButton { icon: "close"; tip: qsTr("Close  ·  Esc"); onClicked: find.close() }
    }
}
