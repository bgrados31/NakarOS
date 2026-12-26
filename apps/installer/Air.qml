// The connection, without leaving the installer: which networks there are, and entering one.
import QtQuick
import Quickshell
import Quickshell.Networking

QtObject {
    id: air
    property bool looks: false              // while the list is on screen
    property string busy: ""                // the one being joined
    property string wrong: ""               // the one that refused the password
    property var pretend: null              // the tests bring their own: { wifi, wired, list }
    readonly property var card: Networking.devices.values.find(d => d.type === DeviceType.Wifi) ?? null
    readonly property bool wired: pretend ? pretend.wired : Networking.devices.values.some(d => d.connected && d.type === DeviceType.Wired)
    readonly property bool has: pretend ? pretend.wifi : card !== null
    readonly property bool on: pretend ? true : Networking.wifiEnabled
    readonly property bool connected: pretend ? pretend.wired || list.some(n => n.connected) : Networking.devices.values.some(d => d.connected)
    readonly property string name: list.find(n => n.connected)?.name ?? ""
    readonly property var list: pretend ? pretend.list : (card?.networks?.values ?? []).filter(n => n.name)
        .map(n => ({ name: n.name, strength: n.signalStrength, secure: n.security !== WifiSecurityType.Open && n.security !== WifiSecurityType.Owe, known: n.known, connected: n.connected }))
        .sort((a, b) => b.connected - a.connected || b.strength - a.strength)
    onLooksChanged: scan()
    onCardChanged: scan()
    function scan() { if (card) card.scannerEnabled = looks; }
    function turnOn() { Networking.wifiEnabled = true; }
    function find(n) { return card?.networks?.values.find(x => x.name === n) ?? null; }
    signal joining(string name, string key)
    function join(n, key) {
        wrong = ""; busy = n; late.restart(); joining(n, key);
        const it = find(n); if (!it) return;
        if (key) it.connectWithPsk(key); else it.connect();
    }
    onNameChanged: if (name === busy) busy = ""
    property Timer late: Timer { interval: 30000; onTriggered: { if (air.busy) air.wrong = air.busy; air.busy = ""; } }
    property Connections ear: Connections {
        target: air.busy ? air.find(air.busy) : null
        ignoreUnknownSignals: true
        function onConnectionFailed(reason) { air.wrong = air.busy; air.busy = ""; }
    }
}
