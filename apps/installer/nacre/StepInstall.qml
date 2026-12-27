// While it works: the pearl fills up, and Nako rides the wave (Face.qml). Below, how much and what it is doing.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    Line { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 84 } title: true; size: 52; text: qsTr("%1%").arg(Math.floor(step.app.progress * 100)) }
    Line { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 56 } quiet: true; text: step.app.left > 0 ? step.app.left === 1 ? qsTr("About 1 minute left") : qsTr("About %1 minutes left").arg(step.app.left) : qsTr("Don't turn off the computer or take out the USB") }
}
