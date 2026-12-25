import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Hours

// Alarms as cards. Click to edit; toggle switch to enable or disable.
Item {
    id: page
    required property var app
    signal edit(var alarm)
    Flickable {
        id: flick
        visible: page.app.alarms.length > 0
        x: Theme.rim; width: parent.width - 2 * Theme.rim; height: parent.height
        contentHeight: col.height + Theme.under + Theme.rim
        clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            y: Theme.under; width: flick.width
            SectionHead { width: parent.width; text: page.app.upcoming ? page.app.until(page.app.upcoming.at) : qsTr("None set") }
            Columns { id: grid; width: flick.width; want: 260 }
            Item {
                width: parent.width; height: grid.tall(page.app.alarms.length, 124)
                Repeater {
                    model: page.app.alarms
                    Slab {
                        id: card
                        required property var modelData
                        required property int index
                        readonly property bool on: page.app.alive(modelData)
                        x: grid.cellX(index); y: grid.cellY(index, 124); width: grid.w; height: 124; hot: mouse.containsMouse
                        Accessible.role: Accessible.Button; Accessible.name: modelData.hour + " " + modelData.name
                        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.edit(card.modelData) }
                        Say { x: 20; y: 14; title: true; size: 42; text: { const c = Hours.clock(card.modelData.hour); return c.h + ":" + Hours.two(c.m); } color: card.on ? Theme.cream : Theme.muted }
                        Say { x: 20; y: 68; width: parent.width - 40; size: 14; strong: 620; text: card.modelData.name || qsTr("Alarm"); color: card.on ? Theme.cream : Theme.muted }
                        Say { x: 20; y: 90; width: parent.width - 40; quiet: true; size: 13; text: page.app.daysText(card.modelData.days) }
                        Switch { anchors.right: parent.right; anchors.rightMargin: 20; y: 30; on: card.on; name: qsTr("On", "alarm"); onToggled: page.app.toggleAlarm(card.modelData) }
                    }
                }
            }
            Say { width: parent.width; topPadding: 16; wrapMode: Text.Wrap; quiet: true; size: 13; text: qsTr("They ring even if you close Clock, but the computer has to be on and awake.") }
        }
    }
    ScrollBar { target: flick; visible: flick.visible && flick.contentHeight > flick.height + 1; x: parent.width - width - Math.max(0, (Theme.rim - width) / 2); y: Theme.under; height: Math.max(0, parent.height - y - Theme.rim) }
    Blank {
        visible: page.app.ready && !page.app.alarms.length
        anchors.verticalCenterOffset: 24
        icon: "bell"; title: qsTr("No alarms"); text: qsTr("They ring even if you close Clock, but the computer has to be on and awake.")
        action: qsTr("New alarm"); onClicked: page.edit(null)
    }
}
