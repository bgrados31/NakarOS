import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Hours

// Timers: common presets one click away, plus running timers.
Item {
    id: page
    required property var app
    signal other()
    readonly property var usual: [1, 3, 5, 10, 15, 20, 25, 30, 45, 60, 90]
    Flickable {
        id: flick
        x: Theme.rim; width: parent.width - 2 * Theme.rim; height: parent.height
        contentHeight: col.height + Theme.under + Theme.rim
        clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            y: Theme.under; width: flick.width
            SectionHead { visible: page.app.timers.length > 0; width: parent.width; text: qsTr("Running"); count: page.app.timers.length > 1 ? String(page.app.timers.length) : "" }
            Columns { id: grid; width: flick.width; want: 300 }
            Item {
                visible: page.app.timers.length > 0
                width: parent.width; height: grid.tall(page.app.timers.length, 148) + 24
                Repeater {
                    model: page.app.timers.length
                    Slab {
                        id: card
                        required property int index
                        readonly property var t: page.app.timers[index] || ({ total: 1, remains: 0 })
                        readonly property double rest: page.app.left(t)
                        readonly property bool going: t.end > page.app.now
                        readonly property bool over: t.end > 0 && !going
                        x: grid.cellX(index); y: grid.cellY(index, 148); width: grid.w; height: 148; picked: over
                        Say { x: 20; y: 16; width: parent.width - 76; quiet: true; size: 13; text: card.t.name || Hours.span(card.t.total) }
                        RoundButton { anchors.right: parent.right; anchors.rightMargin: 10; y: 8; size: 32; icon: "close"; tip: qsTr("Remove"); onClicked: page.app.removeTimer(card.t.id) }
                        Say { x: 20; y: 36; title: true; size: 42; text: Hours.span(card.rest); color: card.over ? Theme.accentText : card.going ? Theme.cream : Theme.muted }
                        Fill { x: 20; y: 92; width: parent.width - 40; level: card.rest / card.t.total }
                        Row {
                            x: 12; y: 104; spacing: 4
                            RoundButton { visible: !card.over; icon: card.going ? "pause" : "play"; tip: card.going ? qsTr("Pause") : qsTr("Resume"); onClicked: page.app.pauseTimer(card.t.id) }
                            RoundButton { icon: "refresh"; tip: qsTr("Start again"); onClicked: page.app.againTimer(card.t.id) }
                            RoundButton { label: qsTr("+1 min"); tip: qsTr("One more minute"); onClicked: page.app.moreTimer(card.t.id) }
                        }
                        Say { anchors.right: parent.right; anchors.rightMargin: 20; y: 113; quiet: true; size: 13; text: card.over ? qsTr("Time is up") : card.going ? qsTr("Until %1").arg(Qt.formatTime(new Date(card.t.end), "h:mm")) : qsTr("Paused") }
                    }
                }
            }
            SectionHead { width: parent.width; text: qsTr("Start one") }
            Columns { id: tiles; width: flick.width; want: 118; count: page.usual.length + 1 }
            Item {
                width: parent.width; height: tiles.tall(page.usual.length + 1, 84)
                Repeater {
                    model: page.usual.concat([0])
                    Slab {
                        id: tile
                        required property int modelData
                        required property int index
                        x: tiles.cellX(index); y: tiles.cellY(index, 84); width: tiles.w; height: 84; hot: mouse.containsMouse
                        Accessible.role: Accessible.Button; Accessible.name: modelData ? qsTr("%1 minutes").arg(modelData) : qsTr("Another time")
                        VIcon { visible: !tile.modelData; anchors.horizontalCenter: parent.horizontalCenter; y: 18; name: "plus"; size: 24; color: Theme.accentText }
                        Say { visible: tile.modelData > 0; anchors.horizontalCenter: parent.horizontalCenter; y: 13; title: true; size: 28; text: tile.modelData }
                        Say { anchors.horizontalCenter: parent.horizontalCenter; y: 51; quiet: true; size: 13; text: tile.modelData ? qsTr("min") : qsTr("Other", "one") }
                        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (tile.modelData) { page.app.startTimer(tile.modelData * 60000); flick.contentY = 0; } else page.other() }
                    }
                }
            }
        }
    }
    ScrollBar { target: flick; visible: flick.visible && flick.contentHeight > flick.height + 1; x: parent.width - width - Math.max(0, (Theme.rim - width) / 2); y: Theme.under; height: Math.max(0, parent.height - y - Theme.rim) }
}
