import QtQuick
import Nakar.Nacre

// Minimal extension of the shared Section part to add the flash highlight when arriving from search (`anchorId`).
Section {
    id: asec
    property var app: null
    property string anchorId: ""

    readonly property bool anchorMatch: !!app && anchorId !== "" && app.anchorId === anchorId
    readonly property int anchorTick: app ? app.anchorTick : 0

    onAnchorTickChanged: {
        if (anchorMatch) {
            picked = true;
            flashTimer.restart();
        }
    }
    Component.onCompleted: {
        if (anchorMatch) {
            picked = true;
            flashTimer.restart();
        }
    }

    Timer {
        id: flashTimer
        interval: 1600
        repeat: false
        onTriggered: asec.picked = false
    }
}
