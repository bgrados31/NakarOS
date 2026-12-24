// Bluetooth devices: connect, pair, and forget.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    readonly property var blue: nakar ? nakar.system.bluetooth : null
    title: qsTr("Bluetooth"); toggler: true; lit: blue?.on ?? false
    onChanges: on => blue.set(on)
    onBlueChanged: if (blue) blue.scan = true
    Component.onDestruction: if (blue) blue.scan = false
    Say { visible: !root.lit; leftPadding: 14; quiet: true; text: qsTr("Bluetooth is turned off.") }
    ListView {
        id: list
        visible: root.lit
        width: parent.width; height: Math.min(contentHeight, 380); clip: true; boundsBehavior: Flickable.StopAtBounds; spacing: 2
        model: root.lit && root.blue ? root.blue.list : []
        delegate: ItemRow {
            id: one
            required property var modelData
            icon: modelData.kind; title: modelData.name; chosen: modelData.connected
            detail: modelData.busy ? qsTr("One moment…") : modelData.connected ? modelData.battery >= 0 ? qsTr("Connected · %1% battery").arg(Math.round(modelData.battery * 100)) : qsTr("Connected", "device") : modelData.paired ? qsTr("Paired") : qsTr("New")
            onTouches: root.blue.toggle(modelData.id)
            RoundButton { visible: one.modelData.paired; size: 30; iconSize: 15; icon: "trash"; tip: qsTr("Forget"); onClicked: root.blue.forget(one.modelData.id) }
        }
    }
    Say { visible: root.lit; leftPadding: 14; quiet: true; size: 13; text: qsTr("Searching for nearby devices…") }
}
