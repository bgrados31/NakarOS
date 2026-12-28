import QtQuick

// Minimize, maximize and close, for the bars of the angular faces. `win` is the AppWindow. When the bar (`room`) narrows, close is the last to go.
Row {
    id: row
    required property var win
    property real room: win.width
    property bool canFull: false            // also the whole screen, for what is looked at or read
    visible: win.carried !== true            // the bar of the desktop has them
    signal fullClicked()
    signal closeClicked()
    WindowButton { visible: row.canFull && row.room >= 560; kind: "full"; tip: qsTr("Full screen"); onClicked: row.fullClicked() }
    WindowButton { visible: row.room >= 340; kind: "min"; tip: qsTr("Minimize"); onClicked: row.win.minimized = true }
    WindowButton { visible: row.room >= 260; kind: row.win.maximized ? "unmax" : "max"; tip: row.win.maximized ? qsTr("Restore") : qsTr("Maximize"); onClicked: row.win.maximized = !row.win.maximized }
    WindowButton { tip: qsTr("Close"); onClicked: row.closeClicked() }
}
