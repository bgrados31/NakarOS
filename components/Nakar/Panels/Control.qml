// Control center: networks, sound, brightness, and everyday toggles. Items with options open them right here.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    required property var signals
    readonly property var s: nakar.system
    property string page: nakar.panelPage           // "", wifi, bluetooth, sound, screen, or app:ID, one of those in the background
    readonly property Item preview: page === "" ? start : sheet.item
    implicitHeight: preview ? preview.implicitHeight : 0
    function time(sec) { const m = Math.round(sec / 60), h = Math.floor(m / 60); return h ? (m % 60 ? qsTr("%1 h %2 min").arg(h).arg(m % 60) : qsTr("%1 h").arg(h)) : qsTr("%1 min").arg(m) }

    Column {
        id: start
        width: parent.width; spacing: 12
        opacity: root.page === "" ? 1 : 0; visible: opacity > 0; x: root.page === "" ? 0 : -40
        Behavior on opacity { NumberAnimation { duration: 160 } }
        Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        Item {
            width: parent.width; height: 38
            Say {
                x: 4; anchors.verticalCenter: parent.verticalCenter; title: true; size: 20
                text: root.s.battery.present ? qsTr("%1%").arg(Math.round(root.s.battery.level * 100)) : qsTr("Control center")
            }
            Say {
                visible: root.s.battery.present; x: 74; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13; width: parent.width - 74 - 118
                text: root.s.battery.charging ? root.s.battery.left > 60 ? qsTr("Full in %1").arg(root.time(root.s.battery.left)) : qsTr("Connected to power") : root.s.battery.left > 60 ? qsTr("%1 left").arg(root.time(root.s.battery.left)) : qsTr("On battery")
            }
            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                RoundButton { size: 38; icon: "gear"; tip: qsTr("Settings"); onClicked: root.nakar.launch("settings") }
                RoundButton { size: 38; icon: "power"; tip: qsTr("Power & session"); onClicked: root.nakar.show("session") }
            }
        }
        Row {
            width: parent.width; spacing: 8
            readonly property bool two: netTile.visible && blue.visible
            QuickTile {
                id: netTile
                visible: root.s.network.present; width: parent.two ? (parent.width - 8) / 2 : parent.width
                icon: root.s.network.wired ? "cable" : root.s.network.connected ? "wifi" : "wifiOff"; tone: root.signals.network
                lit: root.s.network.connected; more: root.s.network.hasWifi
                title: root.s.network.wired ? qsTr("Wired") : qsTr("Wi-Fi")
                detail: root.s.network.wired ? qsTr("Connected", "device") : root.s.network.connected ? root.s.network.name : root.s.network.wifi ? qsTr("Not connected") : qsTr("Off")
                onTouches: if (root.s.network.wired) root.page = "wifi"; else root.s.network.setWifi(!root.s.network.wifi)
                onOpens: root.page = "wifi"
            }
            QuickTile {
                id: blue
                visible: root.s.bluetooth.present; width: netTile.visible ? (parent.width - 8) / 2 : parent.width
                icon: root.s.bluetooth.connected.length ? root.s.bluetooth.connected[0].kind : "bluetooth"; tone: root.signals.network; lit: root.s.bluetooth.on; more: true
                title: qsTr("Bluetooth"); detail: !root.s.bluetooth.on ? qsTr("Off") : root.s.bluetooth.connected.length === 1 ? root.s.bluetooth.connected[0].name : root.s.bluetooth.connected.length ? qsTr("%1 connected").arg(root.s.bluetooth.connected.length) : qsTr("On")
                onTouches: root.s.bluetooth.set(!root.s.bluetooth.on)
                onOpens: root.page = "bluetooth"
            }
        }
        Gauge {
            visible: root.s.sound.present; width: parent.width; more: true
            icon: root.s.sound.muted ? "mute" : "speaker"; value: root.s.sound.volume; off: root.s.sound.muted
            onSets: v => root.s.sound.setVolume(v); onTouches: root.s.sound.toggleMute(); onOpens: root.page = "sound"
        }
        Gauge {
            visible: root.s.brightness.present; width: parent.width; more: root.s.night.present
            icon: "sun"; value: root.s.brightness.level
            onSets: v => root.s.brightness.set(v); onOpens: root.page = "screen"
        }
        // What is turned on and off. Three in a row, and the last row filled: none is left alone with a gap beside it
        Item {
            id: quick
            width: parent.width; height: Math.ceil(on.length / 3) * 80 - 8
            readonly property var on: [look, hush, warm, awake, mic, power].filter(t => t.wanted)
            component Short: Rectangle {
                id: tile
                property bool wanted: true
                property string icon: ""
                property string title: ""
                property color tone: Theme.red
                property bool lit: false
                signal touches()
                property var kin: quick.on           // the ones it shares rows with
                property bool door: false            // it opens something else, and is never on
                readonly property int at: kin.indexOf(tile)
                readonly property int row: Math.floor(at / 3)
                readonly property int mates: Math.min(3, kin.length - row * 3)
                visible: wanted; x: (at % 3) * (width + 8); y: row * 80; width: (quick.width - 8 * (mates - 1)) / mates; height: 72; radius: Theme.r(20)
                color: lit ? tone : door ? Theme.creamA(press.containsMouse ? .13 : .07) : Theme.fade(Theme.panel, press.containsMouse ? .78 : .5)
                scale: press.pressed && !Theme.plain ? .96 : 1
                Accessible.role: door ? Accessible.Button : Accessible.CheckBox; Accessible.name: title; Accessible.checked: lit
                Behavior on color { ColorAnimation { duration: 140 } }
                Behavior on scale { NumberAnimation { duration: 110 } }
                VIcon { x: 14; y: 12; size: 22; name: tile.icon; color: tile.lit ? "#ffffff" : Theme.cream }
                Say { x: 14; y: 44; width: parent.width - 22; size: 13; text: tile.title; color: tile.lit ? "#ffffff" : Theme.cream }
                MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tile.touches() }
            }
            Short { id: look; icon: root.nakar.mode.dark ? "moon" : "sun"; title: root.nakar.mode.dark ? qsTr("Dark") : qsTr("Light"); tone: "#6b62d9"; lit: root.nakar.mode.dark; onTouches: root.nakar.mode.toggle() }
            Short { id: hush; icon: root.nakar.notices.quiet ? "belloff" : "bell"; title: qsTr("Do not disturb"); tone: "#c2572f"; lit: root.nakar.notices.quiet; onTouches: root.nakar.notices.setQuiet(!root.nakar.notices.quiet) }
            Short { id: warm; wanted: root.s.night.present; icon: "lamp"; title: qsTr("Night light"); tone: "#a96a12"; lit: root.s.night.on; onTouches: root.s.night.toggle() }
            Short { id: awake; wanted: root.s.awake.present; icon: "coffee"; title: qsTr("Keep awake"); tone: "#8a5a3c"; lit: root.s.awake.on; onTouches: root.s.awake.toggle() }
            Short { id: mic; wanted: root.s.sound.micPresent; icon: "mic"; title: root.s.sound.micMuted ? qsTr("Mic muted") : qsTr("Microphone"); tone: "#1f8f52"; lit: !root.s.sound.micMuted; onTouches: root.s.sound.toggleMic() }
            Short {
                id: power
                wanted: root.s.power.present
                readonly property var names: ({saver: qsTr("Power saver"), balanced: qsTr("Balanced"), performance: qsTr("Performance")})
                icon: root.s.power.profile === "saver" ? "leaf" : root.s.power.profile === "performance" ? "bolt" : "speed"
                title: names[root.s.power.profile] ?? ""; tone: "#1f8f52"; lit: root.s.power.profile !== "balanced"
                onTouches: { const o = root.s.power.options; root.s.power.set(o[(o.indexOf(root.s.power.profile) + 1) % o.length]) }
            }
        }
        // What opens something else
        Item {
            id: doors
            width: parent.width; height: 72
            readonly property var on: [shot, paste, all].filter(t => t.wanted)
            Short { id: shot; kin: doors.on; door: true; icon: "shot"; title: qsTr("Capture"); onTouches: root.nakar.show("capture") }
            Short { id: paste; kin: doors.on; door: true; wanted: root.s.clipboard.present; icon: "paste"; title: qsTr("Clipboard"); onTouches: root.nakar.show("clipboard") }
            Short { id: all; kin: doors.on; door: true; icon: "grid"; title: qsTr("Windows"); onTouches: { root.nakar.panel = ""; root.nakar.windows.overview() } }
        }
        Music { visible: root.s.media.present; width: parent.width; nakar: root.nakar; tone: root.signals.music }
        Column {
            visible: root.s.tray.length > 0; width: parent.width; spacing: 8
            Say { quiet: true; size: 13; text: qsTr("In the background") }
            Flow {
                width: parent.width; spacing: 8
                Repeater { model: root.s.tray; Resident { required property var modelData; nakar: root.nakar; item: modelData; named: true; width: Math.min(implicitWidth, root.width) } }
            }
        }
    }
    Loader {
        id: sheet
        width: parent.width
        active: root.page !== ""
        opacity: root.page !== "" ? 1 : 0; x: root.page !== "" ? 0 : 40
        Behavior on opacity { NumberAnimation { duration: 200 } }
        Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        source: root.page === "wifi" ? "Networks.qml" : root.page === "bluetooth" ? "Bluetooth.qml" : root.page === "sound" ? "Sound.qml" : root.page === "screen" ? "Display.qml" : root.page.startsWith("app:") ? "Choices.qml" : ""
        onLoaded: { if (root.page.startsWith("app:")) item.which = Qt.binding(() => root.page.slice(4)); item.nakar = root.nakar; item.width = Qt.binding(() => root.width); item.returns.connect(() => root.page = "") }
    }
}
