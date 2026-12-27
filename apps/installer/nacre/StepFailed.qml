// It stopped halfway: what happened, and what the computer said, for whoever can read it.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter; y: parent.height * 0.5; width: 720; height: Math.min(parent.height - y - 116, said.implicitHeight + 74); radius: 28; color: Ink.fill; border { width: 1; color: Ink.line }
        Line { x: 24; y: 18; strong: 650; text: qsTr("What the computer said") }
        Pill { anchors { right: parent.right; rightMargin: 14; top: parent.top; topMargin: 10 } tall: 36; icon: "copy"; label: qsTr("Copy"); onClicked: step.app.copyText(said.text) }
        Flickable {
            x: 24; y: 54; width: parent.width - 48; height: parent.height - 70; contentHeight: said.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
            Text { id: said; width: parent.width; wrapMode: Text.WrapAnywhere; textFormat: Text.PlainText; color: Ink.dim; font { family: "monospace"; pixelSize: 13 } text: step.app.failure ? step.app.failure.detail || "—" : "" }
        }
    }
}
