// A long list inside a panel: it fades where it goes on, and its bar is only as visible as it needs to be.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

ListView {
    id: roll
    property color back: Ink.panel       // what is behind, to fade into
    clip: true; boundsBehavior: Flickable.StopAtBounds; highlightMoveDuration: 0
    Rectangle { parent: roll; visible: roll.contentY > roll.originY + 1; width: parent.width - 12; height: 22; gradient: Gradient { GradientStop { position: 0; color: roll.back } GradientStop { position: 1; color: Theme.fade(roll.back, 0) } } }
    Rectangle { parent: roll; visible: !roll.atYEnd; anchors.bottom: parent.bottom; width: parent.width - 12; height: 26; gradient: Gradient { GradientStop { position: 0; color: Theme.fade(roll.back, 0) } GradientStop { position: 1; color: roll.back } } }
    Rectangle {
        parent: roll; visible: roll.contentHeight > roll.height + 1
        anchors.right: parent.right; anchors.rightMargin: 1
        width: grip.containsMouse || grip.pressed ? 6 : 4; radius: 3; color: Ink.foam; opacity: grip.containsMouse || grip.pressed || roll.moving ? 0.6 : 0.26
        height: Math.max(36, roll.visibleArea.heightRatio * roll.height); y: (roll.height - height) * Math.max(0, Math.min(1, (roll.contentY - roll.originY) / Math.max(1, roll.contentHeight - roll.height)))
        Behavior on opacity { NumberAnimation { duration: 160 } }
        MouseArea { id: grip; property real from: 0; anchors { fill: parent; leftMargin: -8; rightMargin: -4 } hoverEnabled: true; preventStealing: true; onPressed: m => from = m.y
            onPositionChanged: m => { if (pressed) roll.contentY = roll.originY + Math.max(0, Math.min(1, (parent.y + m.y - from) / Math.max(1, roll.height - parent.height))) * (roll.contentHeight - roll.height); } }
    }
}
