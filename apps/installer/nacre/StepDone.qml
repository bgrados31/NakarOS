// It is done. If something could not be downloaded, it says what and where to get it.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "../Shop.js" as Shop

Item {
    id: step
    required property var app
    required property var face
    readonly property var lacks: (app.later ? [qsTr("the NVIDIA driver, in Settings")] : []).concat(app.missing.length ? [qsTr("%1, in the Store").arg(app.missing.map(Shop.name).join(", "))] : [])
    Rectangle {
        visible: step.lacks.length > 0; anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 106 } width: 620; height: told.height + 32; radius: 24; color: Ink.fill; border { width: 1; color: Ink.line }
        VIcon { x: 20; y: 18; name: "info"; size: 20; color: Ink.dim }
        Column { id: told; x: 54; y: 16; width: parent.width - 74; spacing: 3; Line { width: parent.width; wrapMode: Text.Wrap; strong: 650; text: qsTr("Something could not be downloaded") } Repeater { model: step.lacks; Line { required property string modelData; width: told.width; wrapMode: Text.Wrap; quiet: true; size: 14; text: qsTr("Add it when you have internet: %1").arg(modelData) } } }
    }
}
