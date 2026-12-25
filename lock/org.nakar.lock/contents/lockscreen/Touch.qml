// The fingerprint reader, for a theme's view: KDE says only how it ended, and the reader itself says when a finger touches it.
// It only listens; who reads the finger and lets the person in is PAM. Apart: without this module of Plasma, only this file fails to load.
import QtQuick
import org.kde.plasma.workspace.dbus as DBus

Item {
    id: touch
    property bool on: false             // a finger is on the reader
    property bool told: false           // that one was not known, and it has just been said
    property string reader: "/net/reactivated/Fprint/Device/0"
    signal missed()
    Timer { id: soon; interval: 1500; onTriggered: touch.told = false }
    Component.onCompleted: {
        const asked = DBus.SystemBus.asyncCall({ service: "net.reactivated.Fprint", path: "/net/reactivated/Fprint/Manager", iface: "net.reactivated.Fprint.Manager", member: "GetDefaultDevice", arguments: [] })
        asked.finished.connect(() => { if (!asked.isError && asked.value) touch.reader = asked.value.toString() })
    }
    component Heard: DBus.SignalWatcher { busType: DBus.BusType.System; service: "net.reactivated.Fprint"; path: touch.reader }
    Heard {
        iface: "org.freedesktop.DBus.Properties"
        function dbusPropertiesChanged(whose, changed) {
            const finger = changed["finger-present"]
            if (whose.toString() === "net.reactivated.Fprint.Device" && finger !== undefined) touch.on = finger.toString() === "true"
        }
    }
    // PAM tries several times before giving up: without this, the first ones would go unsaid
    Heard {
        iface: "net.reactivated.Fprint.Device"
        function dbusVerifyStatus(result) { if (result.toString() === "verify-no-match") { touch.told = true; soon.restart(); touch.missed() } }
    }
}
