// What the computer has and what it lacks. Almost always there is nothing to do; with an NVIDIA card, which driver.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    Row {
        id: cards
        visible: !!step.app.computer && step.app.computer.nvidia
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 112 } spacing: 14
        opacity: step.face.orbit.all ? 1 : 0; enabled: opacity > 0
        Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 400 } }
        readonly property real tall: Math.max(own.implicitHeight, open.implicitHeight)
        Card { id: own; width: 300; height: cards.tall; title: qsTr("NVIDIA's own"); text: qsTr("Games and video at full speed"); on: step.app.nvidia; onClicked: step.app.nvidia = true }
        Card { id: open; width: 300; height: cards.tall; title: qsTr("The open-source one"); text: qsTr("Already here; games run slower"); on: !step.app.nvidia; onClicked: step.app.nvidia = false }
    }
}
