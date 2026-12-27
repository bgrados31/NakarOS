// Everything that was chosen, one tile for each step: pressing it goes there and comes back.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "../Languages.js" as Languages

Item {
    id: step
    required property var app
    required property var face
    readonly property var values: ({
        language: Languages.name(app.tongue), place: app.city ? app.city.city : "—", keyboard: face.board(app.layout, app.variant),
        connection: app.air.wired ? qsTr("Network cable") : app.air.name || qsTr("No connection", "installer"),
        computer: !app.computer || !app.computer.nvidia || app.calm ? qsTr("Everything works") : app.nvidia ? qsTr("NVIDIA's own") : qsTr("The open-source one"),
        cards: app.calm ? qsTr("Only one") : app.power ? qsTr("The powerful one") : qsTr("Both", "graphics cards"),
        programs: !app.programs.length ? qsTr("None more") : app.programs.length === 1 ? qsTr("1 program") : qsTr("%1 programs").arg(app.programs.length),
        disk: face.loses ? qsTr("%1 is erased").arg(face.loses) : qsTr("%1 GB for NakarOS").arg(face.gb(app.mine)), you: app.person.trim().split(/\s+/)[0]
    })
    Grid {
        anchors.horizontalCenter: parent.horizontalCenter; y: Math.min(parent.height * 0.4, parent.height - height - 116); columns: 3; spacing: 12
        Repeater {
            model: step.face.steps.slice(0, -1)
            Tap {
                id: tile
                required property var modelData
                readonly property bool danger: modelData.id === "disk" && step.face.loses !== ""
                width: 268; height: 88; radius: 22; grave: danger; name: modelData.name + ": " + step.values[modelData.id]
                onClicked: step.app.change(modelData.id)
                VIcon { x: 18; y: 18; name: tile.modelData.icon; size: 20; color: tile.danger ? Ink.bad : Ink.dim }
                Column { x: 52; y: 15; width: parent.width - x - 14; spacing: 3; Line { width: parent.width; quiet: true; size: 14; text: tile.modelData.name } Line { width: parent.width; strong: 660; size: 16; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 13; color: tile.danger ? Ink.bad : Ink.foam; text: step.values[tile.modelData.id] } }
                Rectangle { anchors { right: parent.right; rightMargin: 12; top: parent.top; topMargin: 12 } width: word.width + 18; height: 24; radius: 9; color: "#17434c"; opacity: tile.hot || tile.activeFocus ? 1 : 0; Behavior on opacity { NumberAnimation { duration: 140 } } Line { id: word; anchors.centerIn: parent; size: 13; strong: 640; text: qsTr("Change") } }
            }
        }
    }
}
