// Which of the two graphics cards does the work, and what it costs.
import QtQuick
import Nakar.Parts

Item {
    id: step
    required property var app
    required property var face
    readonly property var weak: (app.computer?.cards || []).find(c => !c.strong) || { name: "" }
    readonly property var strong: (app.computer?.cards || []).find(c => c.strong) || { name: "" }
    // "NVIDIA GeForce RTX 4050" is said "NVIDIA" when that is enough to tell them apart
    function short(c, other) { return c.maker && c.maker !== other.maker ? c.maker : c.name; }
    readonly property string calm: short(weak, strong)
    readonly property string power: short(strong, weak)
    readonly property bool laptop: !!app.computer?.laptop
    Row {
        id: cards
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 118 } spacing: 14
        readonly property real tall: Math.max(both.implicitHeight, always.implicitHeight, never.implicitHeight)
        Card { id: both; width: 264; height: cards.tall; title: qsTr("Both", "graphics cards"); text: qsTr("%1 every day and %2 in games").arg(step.calm).arg(step.power); marks: step.laptop ? [[qsTr("Battery"), 4], [qsTr("Games"), 5]] : [[qsTr("Saving", "energy"), 4], [qsTr("Games"), 5]]; on: !step.app.power && !step.app.calm; onClicked: { step.app.power = false; step.app.calm = false; } }
        Card { id: always; width: 264; height: cards.tall; title: qsTr("Always %1").arg(step.power); text: step.laptop ? qsTr("All the power, all the time") : qsTr("All the power. Connect your screen to it"); marks: step.laptop ? [[qsTr("Battery"), 2], [qsTr("Games"), 5]] : [[qsTr("Saving", "energy"), 2], [qsTr("Games"), 5]]; on: step.app.power && !step.app.calm; onClicked: { step.app.power = true; step.app.calm = false; } }
        Card { id: never; visible: !!step.app.computer?.calm; width: 264; height: cards.tall; title: qsTr("Only %1").arg(step.calm); text: qsTr("%1 stays off. On some computers, so does the HDMI port").arg(step.power); marks: step.laptop ? [[qsTr("Battery"), 5], [qsTr("Games"), 2]] : [[qsTr("Saving", "energy"), 5], [qsTr("Games"), 2]]; on: step.app.calm; onClicked: { step.app.power = false; step.app.calm = true; } }
    }
}
