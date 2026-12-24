// Wi-Fi networks: connect, disconnect, and forget. The password is asked in the same row.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    readonly property var net: nakar ? nakar.system.network : null
    property string open: ""          // the network whose password is being typed
    title: qsTr("Wi-Fi"); toggler: true; lit: net?.wifi ?? false
    onChanges: on => net.setWifi(on)
    onNetChanged: if (net) net.scan = true
    Component.onDestruction: if (net) net.scan = false
    Say { visible: !root.lit; leftPadding: 14; quiet: true; text: qsTr("Wi-Fi is turned off.") }
    Say { visible: root.lit && !!root.net && !root.net.list.length; leftPadding: 14; quiet: true; text: qsTr("Searching for networks…") }
    ListView {
        id: list
        visible: root.lit
        width: parent.width; height: Math.min(contentHeight, 380); clip: true; boundsBehavior: Flickable.StopAtBounds; spacing: 2
        model: root.lit && root.net ? root.net.list : []
        delegate: Column {
            id: one
            required property var modelData
            readonly property bool bad: root.net.wrong === modelData.name
            readonly property bool asks: root.open === modelData.name || bad && !modelData.connected
            width: list.width; spacing: 6
            ItemRow {
                icon: "wifi"; title: one.modelData.name; chosen: one.modelData.connected
                detail: one.modelData.connected ? qsTr("Connected", "device") : root.net.busy === one.modelData.name ? qsTr("Connecting…") : one.bad ? qsTr("Couldn't connect. Check the password") : one.modelData.known ? qsTr("Saved", "feminine") : ""
                opacity: one.modelData.connected || one.modelData.strength > .35 ? 1 : .7
                onTouches: {
                    if (one.modelData.connected) root.net.leave(one.modelData.name)
                    else if (one.modelData.known || !one.modelData.secure) root.net.join(one.modelData.name, "")
                    else root.open = root.open === one.modelData.name ? "" : one.modelData.name
                }
                VIcon { visible: one.modelData.secure && !one.modelData.known; size: 16; name: "lock"; color: Theme.muted; anchors.verticalCenter: parent.verticalCenter }
                Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12; text: qsTr("%1%").arg(Math.round(one.modelData.strength * 100)) }
                RoundButton { visible: one.modelData.known; size: 30; iconSize: 15; icon: "trash"; tip: qsTr("Forget this network"); onClicked: root.net.forget(one.modelData.name) }
            }
            Row {
                visible: one.asks; x: 14; width: parent.width - 28; spacing: 8
                TextField {
                    id: key
                    width: parent.width - enters.width - 8; hint: qsTr("Network password"); input.echoMode: ver.seen ? TextInput.Normal : TextInput.Password
                    onVisibleChanged: if (visible) focusAll()
                    onAccepted: enters.clicked(null)
                    onCancelled: { root.open = ""; root.net.wrong = "" }
                    RoundButton { id: ver; property bool seen: false; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; on: seen; tip: qsTr("Show password"); onClicked: seen = !seen }
                }
                RoundButton { id: enters; anchors.verticalCenter: parent.verticalCenter; filled: true; size: 42; label: qsTr("Join"); enabled: key.text.length >= 8; onClicked: { root.net.join(one.modelData.name, key.text); root.open = "" } }
            }
        }
    }
}
