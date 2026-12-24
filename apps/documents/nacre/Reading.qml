import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."

// "Continue reading": documents left in progress, each in its glass filled to reading progress.
Item {
    id: reading
    required property var app
    readonly property var items: app.tab === "all" && !app.query ? app.listing.reading : []
    required property var sets               // start-page columns: each glass spans several and together they fill the row
    readonly property int fits: Math.max(1, Math.min(3, Math.floor(sets.n / 2)))
    function first(i) { return i * Math.floor(sets.n / fits) + Math.min(i, sets.n % fits); }
    width: parent ? parent.width : 0
    height: items.length ? row.y + row.height + 24 : 0
    visible: items.length > 0
    SectionHead { width: parent.width; text: qsTr("Continue reading") }
    Item {
        id: row
        y: 38; width: parent.width; height: 124
        Repeater {
            model: reading.items.slice(0, reading.fits)
            Item {
                id: card
                objectName: "edge"
                required property var modelData
                required property int index
                readonly property real done: modelData.page / Math.max(1, modelData.of - 1)
                readonly property int pending: modelData.of - modelData.page - 1
                x: reading.sets.colX(reading.first(index)); width: reading.sets.wide(reading.first(index + 1) - reading.first(index)); height: 124
                Jar { anchors.fill: parent; radius: 20; level: 0.08 + card.done * 0.84; seed: card.modelData.name; opacity: Theme.dark ? 0.75 : 0.6 }
                Rectangle { anchors.fill: parent; radius: 20; color: Theme.creamA(mouse.containsMouse ? 0.05 : 0) }
                Item {
                    id: page
                    x: 18; y: 16; width: 68; height: 92
                    Rectangle { visible: thumb.status === Image.Ready; anchors.fill: thumb; anchors.margins: -1; color: "#ffffff"; border.width: 1; border.color: Qt.rgba(0, 0.1, 0.12, 0.2) }
                    Image {
                        id: thumb
                        readonly property real k: implicitWidth ? Math.min(page.width / implicitWidth, page.height / implicitHeight) : 0
                        anchors.centerIn: parent; width: implicitWidth * k; height: implicitHeight * k
                        source: reading.app.listing.picture(card.modelData); asynchronous: true; sourceSize.width: 200; mipmap: true
                    }
                    Sheet { visible: thumb.status !== Image.Ready; anchors.fill: parent; entry: card.modelData }
                }
                Column {
                    x: 102; width: parent.width - x - 18; anchors.verticalCenter: parent.verticalCenter; spacing: 3
                    Say { width: parent.width; title: true; size: 15.5; wrapMode: Text.Wrap; maximumLineCount: 2; text: Format.stem(card.modelData.name) }
                    Say { width: parent.width; size: 13; text: qsTr("Page %1 of %2").arg(card.modelData.page + 1).arg(card.modelData.of) }
                    Say { width: parent.width; size: 12; color: Theme.creamA(0.7); text: card.pending > 0 ? qsTr("%1 left").arg(card.pending) : qsTr("Almost finished") }
                }
                MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton; onClicked: reading.app.openFile(card.modelData.path) }
                Rectangle {
                    visible: mouse.containsMouse || off.containsMouse
                    anchors.right: parent.right; anchors.top: parent.top; anchors.margins: 10; width: 26; height: 26; radius: 13; color: Theme.fade(Theme.panel, 0.85)
                    VIcon { anchors.centerIn: parent; name: "close"; size: 13; color: Theme.cream }
                    MouseArea { id: off; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: reading.app.sel.only(card.modelData.path), reading.app.actions.act("forget") }
                    Tip { shown: off.containsMouse; text: qsTr("Remove from Continue reading") }
                }
            }
        }
    }
}
