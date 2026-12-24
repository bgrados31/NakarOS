import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Settings card built on the shared Slab part (20 px corners and objectName: "edge").
// All inner content starts and ends at `pad` (16 px); Toggle/PickRow compensate for their 10 px inner margin.
Item {
    id: card
    default property alias content: inner.data
    property var app: null
    property string anchorId: ""
    property bool slim: false
    property real pad: 16
    property bool highlighted: false
    property bool interactive: false
    signal clicked()

    width: parent ? parent.width : 320
    implicitHeight: inner.implicitHeight + 2 * pad
    height: implicitHeight

    readonly property bool anchorMatch: !!app && anchorId !== "" && app.anchorId === anchorId
    readonly property int anchorTick: app ? app.anchorTick : 0

    onAnchorTickChanged: {
        if (anchorMatch) {
            highlighted = true;
            flashTimer.restart();
        }
    }
    Component.onCompleted: {
        if (anchorMatch) {
            highlighted = true;
            flashTimer.restart();
        }
    }

    Timer {
        id: flashTimer
        interval: 1600
        repeat: false
        onTriggered: card.highlighted = false
    }

    Slab {
        anchors.fill: parent
        hot: card.interactive && ma.containsMouse
        picked: card.highlighted
    }

    Column {
        id: inner
        x: card.pad
        y: card.pad
        width: Math.max(0, card.width - 2 * card.pad)
        spacing: 12
    }

    MouseArea {
        id: ma
        anchors.fill: parent
        enabled: card.interactive
        visible: card.interactive
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: card.clicked()
    }
}
