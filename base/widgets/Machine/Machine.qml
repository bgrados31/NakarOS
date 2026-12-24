import QtQuick
import Nakar.Widgets

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    readonly property var s: nakar.system

    readonly property bool hasBattery: s.battery.present
    readonly property real battery: s.battery.level
    readonly property bool loading: s.battery.charging
    readonly property real batteryRemaining: s.battery.left
    readonly property string batteryText: qsTr("%1%").arg(Math.round(battery * 100))
    readonly property string batteryDetail: {
        if (!hasBattery) return ""
        if (batteryRemaining > 60) {
            const m = Math.round(batteryRemaining / 60), h = Math.floor(m / 60)
            const t = h ? (m % 60 ? qsTr("%1 h %2 min").arg(h).arg(m % 60) : qsTr("%1 h").arg(h)) : qsTr("%1 min").arg(m)
            return loading ? qsTr("Full in %1").arg(t) : t
        }
        return loading ? qsTr("Charging") : qsTr("Battery")
    }

    readonly property bool hasNetwork: s.network.present
    readonly property bool connectedNetwork: s.network.connected
    readonly property bool redCable: s.network.wired
    readonly property bool redWifi: s.network.wifi
    readonly property string networkIcon: redCable ? "cable" : connectedNetwork ? "wifi" : "wifiOff"
    readonly property string networkTitle: redCable ? qsTr("Wired") : connectedNetwork ? (s.network.name || qsTr("Wi-Fi")) : qsTr("Wi-Fi")
    readonly property string networkDetail: redCable ? qsTr("Connected", "device") : connectedNetwork ? qsTr("Connected", "device") : redWifi ? qsTr("Not connected") : qsTr("Off")

    readonly property bool hasSound: s.sound.present
    readonly property real volume: s.sound.volume
    readonly property bool silence: s.sound.muted

    readonly property bool hasBrightness: s.brightness.present
    readonly property real brightness: s.brightness.level

    function setVolume(v) { if (hasSound) s.sound.setVolume(Math.max(0, Math.min(1, v))) }
    function toggleSilence() { if (hasSound) s.sound.toggleMute() }
    function setBrightness(v) { if (hasBrightness) s.brightness.set(Math.max(0.01, Math.min(1, v))) }
    function toggleNetwork() {
        if (!hasNetwork) return
        if (redCable || !s.network.hasWifi) nakar.show("control", "wifi")
        else s.network.setWifi(!redWifi)
    }
}
