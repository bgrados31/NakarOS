import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Stopwatch and laps: side by side when there is room, stacked otherwise.
Item {
    id: page
    required property var app
    readonly property var marks: app.watch.turns || []
    // newest to oldest: { n, took, at }
    readonly property var laps: marks.map((at, i) => ({ n: i + 1, took: at - (i ? marks[i - 1] : 0), at: at })).reverse()
    readonly property double best: laps.length > 2 ? Math.min(...laps.map(l => l.took)) : -1
    readonly property double worst: laps.length > 2 ? Math.max(...laps.map(l => l.took)) : -1
    readonly property bool wide: width >= 640
    readonly property bool listed: laps.length > 0 && (wide || height >= 380)
    Item {
        id: dial
        objectName: page.wide && page.listed ? "edge" : "wide"
        width: page.wide && page.listed ? page.width - past.width - Theme.rim : page.width
        height: page.wide || !page.listed ? page.height : 220
        Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
        Column {
            anchors.centerIn: parent; spacing: dial.height < 210 ? 8 : 20
            Say { anchors.horizontalCenter: parent.horizontalCenter; title: true; size: Math.max(38, Math.min(96, dial.width * 0.17, dial.height * 0.32)); font.features: ({ tnum: 1 }); text: page.app.exact(page.app.elapsed) }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter; spacing: 8
                RoundButton { size: 48; soft: true; icon: "restore"; iconSize: 22; tip: qsTr("Reset"); enabled: page.app.elapsed > 0; onClicked: page.app.zero() }
                RoundButton { size: 48; filled: true; icon: page.app.running ? "pause" : "play"; iconSize: 24; label: dial.width < 300 ? "" : page.app.running ? qsTr("Stop") : page.app.elapsed > 0 ? qsTr("Resume") : qsTr("Get started"); tip: qsTr("Space"); onClicked: page.app.startStop() }
                RoundButton { size: 48; soft: true; icon: "bookmark"; iconSize: 22; tip: qsTr("Record a lap  ·  Enter"); enabled: page.app.running; onClicked: page.app.lap() }
            }
        }
    }
    Item {
        id: past
        visible: page.listed
        objectName: page.wide ? "panel" : "wide"
        x: page.wide ? page.width - width : 0; y: page.wide ? 0 : dial.height + Theme.gutter
        width: page.wide ? Math.max(280, Math.min(420, page.width * 0.38)) : page.width; height: page.height - y
        Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
        Say { x: 20; y: 16; height: 26; verticalAlignment: Text.AlignVCenter; title: true; size: 18; text: qsTr("Laps") }
        ListView {
            id: list
            x: 8; y: 54; width: parent.width - 16; height: parent.height - y - 8
            clip: true; boundsBehavior: Flickable.StopAtBounds; model: page.laps
            delegate: Item {
                id: row
                required property var modelData
                readonly property color ink: modelData.took === page.best ? Theme.teal : modelData.took === page.worst ? Theme.danger : Theme.cream
                width: list.width; height: 40
                Say { x: 12; width: 40; anchors.verticalCenter: parent.verticalCenter; quiet: true; text: row.modelData.n }
                Say { anchors.right: total.left; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; strong: 660; size: 15; font.features: ({ tnum: 1 }); text: page.app.exact(row.modelData.took); color: row.ink }
                Say { id: total; anchors.right: parent.right; anchors.rightMargin: 12; width: 84; horizontalAlignment: Text.AlignRight; anchors.verticalCenter: parent.verticalCenter; quiet: true; font.features: ({ tnum: 1 }); text: page.app.exact(row.modelData.at) }
            }
        }
        ScrollBar { target: list; x: parent.width - 10; y: list.y; height: list.height - 12 }
    }
}
