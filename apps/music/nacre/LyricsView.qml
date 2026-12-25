import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Clickable synced lyrics: follows playback (no own timers; 0 % CPU when paused).
Item {
    id: root
    required property var app
    property bool large: false
    readonly property var lyr: app.lyrics || ({ synced: false, instrumental: false, source: "", lines: [] })
    readonly property var lines: lyr.lines || []
    readonly property bool synced: !!lyr.synced
    readonly property real posMs: app.state ? (app.state.posMs || 0) : 0
    readonly property bool hasQueue: (app.queue && app.queue.items) ? app.queue.items.length > 0 : false

    readonly property int activeIndex: {
        if (!synced || !lines.length) return -1;
        let idx = -1;
        for (let i = 0; i < lines.length; i++) {
            if ((lines[i].t || 0) <= posMs + 180) idx = i;
            else break;
        }
        return idx;
    }

    onActiveIndexChanged: {
        if (activeIndex >= 0 && list.visible && !list.moving) {
            list.positionViewAtIndex(activeIndex, ListView.Center);
        }
    }

    ListView {
        id: list
        anchors.fill: parent
        clip: true
        visible: root.lines.length > 0
        model: root.lines
        spacing: root.large ? 16 : 12
        topMargin: root.synced
                 ? Math.max(24, Math.round(height * 0.36))
                 : Math.max(20, Math.round((height - root.lines.length * (root.large ? 44 : 38)) / 2))
        bottomMargin: Math.max(40, Math.round(height * 0.40))
        boundsBehavior: Flickable.StopAtBounds
        onCountChanged: if (count > 0 && root.activeIndex >= 0) Qt.callLater(() => list.positionViewAtIndex(root.activeIndex, ListView.Center))
        delegate: Item {
            id: lineItem
            required property var modelData
            required property int index
            readonly property bool current: root.synced && index === root.activeIndex
            readonly property bool past: root.synced && root.activeIndex >= 0 && index < root.activeIndex
            width: list.width - 12
            height: txt.implicitHeight + 10

            Rectangle {
                anchors.fill: parent
                radius: Theme.r(12)
                color: hoverLine.containsMouse && root.synced ? Theme.creamA(0.08) : "transparent"
            }
            Text {
                id: txt
                x: 8
                width: parent.width - 16
                anchors.verticalCenter: parent.verticalCenter
                wrapMode: Text.Wrap
                font.family: Theme.ui
                font.pixelSize: lineItem.current ? (root.large ? 22 : 20) : (root.large ? 18 : 16)
                font.weight: lineItem.current ? 700 : 500
                color: lineItem.current ? Theme.cream : lineItem.past ? Theme.creamA(0.42) : Theme.creamA(0.68)
                text: lineItem.modelData.text || ""
            }
            MouseArea {
                id: hoverLine
                anchors.fill: parent
                enabled: root.synced && lineItem.modelData.t !== undefined
                hoverEnabled: true
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: root.app.seek(lineItem.modelData.t)
            }
        }
    }

    ScrollBar {
        target: list
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
    }

    Column {
        visible: root.lines.length === 0
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 320)
        spacing: 10
        VIcon {
            anchors.horizontalCenter: parent.horizontalCenter
            name: root.lyr.instrumental ? "music" : "lines"
            size: 32
            color: Theme.muted
        }
        Say {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            size: 15
            strong: 600
            text: root.app.lyricsLoading
                ? qsTr("Looking up lyrics…")
                : root.lyr.instrumental
                ? qsTr("Instrumental track")
                : qsTr("No lyrics for this song")
        }
        Say {
            visible: !root.app.lyricsLoading && !root.lyr.instrumental
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            quiet: true
            size: 13
            wrapMode: Text.Wrap
            text: root.hasQueue
                ? qsTr("While it plays, you can view and reorder what comes next in the queue.")
                : qsTr("If the song has embedded lyrics or is on LRCLIB, they will appear here.")
        }
        RoundButton {
            visible: !root.app.lyricsLoading && root.hasQueue
            anchors.horizontalCenter: parent.horizontalCenter
            size: 38
            soft: true
            icon: "playlist"
            label: qsTr("View queue")
            onClicked: root.app.nowPanel = "queue"
        }
    }
}
