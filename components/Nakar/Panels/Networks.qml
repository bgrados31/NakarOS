// Wi-Fi networks: connect, disconnect, and forget. The password is asked in the same row.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    readonly property var net: nakar ? nakar.system.network : null
    property string open: ""          // the network whose password is being typed
    // Every search brings the list again: the rows are kept by name, so the password being typed stays where it is.
    // And while one is being typed nothing changes places: what is new goes last
    readonly property var names: lit && net ? net.list.map(n => n.name) : []
    property var rows: names
    onNamesChanged: rows = open ? rows.filter(n => names.includes(n)).concat(names.filter(n => !rows.includes(n))) : names
    onOpenChanged: if (!open) rows = names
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
        model: ScriptModel { values: root.rows }
        delegate: Column {
            id: one
            required property string modelData
            readonly property var it: root.net?.list.find(n => n.name === modelData) ?? ({name: modelData, strength: 0, secure: true, known: false, connected: false})
            readonly property bool bad: root.net.wrong === modelData
            readonly property bool asks: root.open === modelData || bad && !it.connected
            width: list.width; spacing: 6
            ItemRow {
                icon: "wifi"; title: one.it.name; chosen: one.it.connected
                detail: one.it.connected ? qsTr("Connected", "device") : root.net.busy === one.it.name ? qsTr("Connecting…") : one.bad ? qsTr("Couldn't connect. Check the password") : one.it.known ? qsTr("Saved", "feminine") : ""
                opacity: one.it.connected || one.it.strength > .35 ? 1 : .7
                onTouches: {
                    if (one.it.connected) root.net.leave(one.it.name)
                    else if (one.it.known || !one.it.secure) root.net.join(one.it.name, "")
                    else root.open = root.open === one.it.name ? "" : one.it.name
                }
                VIcon { visible: one.it.secure && !one.it.known; size: 16; name: "lock"; color: Theme.muted; anchors.verticalCenter: parent.verticalCenter }
                Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12; text: qsTr("%1%").arg(Math.round(one.it.strength * 100)) }
                RoundButton { visible: one.it.known; size: 30; iconSize: 15; icon: "trash"; tip: qsTr("Forget this network"); onClicked: root.net.forget(one.it.name) }
            }
            Row {
                visible: one.asks; x: 14; width: parent.width - 28; spacing: 8
                TextField {
                    id: key
                    width: parent.width - enters.width - 8; hint: qsTr("Network password"); room: 36; input.echoMode: ver.seen ? TextInput.Normal : TextInput.Password
                    onVisibleChanged: if (visible) focusAll()
                    onAccepted: enters.clicked(null)
                    onCancelled: { root.open = ""; root.net.wrong = "" }
                    RoundButton { id: ver; property bool seen: false; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; on: seen; tip: qsTr("Show password"); onClicked: seen = !seen }
                }
                RoundButton { id: enters; anchors.verticalCenter: parent.verticalCenter; filled: true; size: 42; label: qsTr("Join"); enabled: key.text.length >= 8; onClicked: { root.net.join(one.it.name, key.text); root.open = "" } }
            }
        }
    }
}
