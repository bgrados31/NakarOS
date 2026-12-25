import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Pages 1 and 2 in Nacre: Network & Internet and Bluetooth using Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows).
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property bool isNetwork: !app || app.pageId === "network"
    readonly property var network: app && app.be && app.be.network ? app.be.network : ({})
    readonly property var bt: app && app.be && app.be.bluetooth ? app.be.bluetooth : ({})
    readonly property var wifi: network.wifi || ({})
    readonly property var eth: network.wired || ({})
    readonly property string ssid: wifi.connected ? wifi.ssid || "" : ""        // the one in use
    readonly property var dns: network.dns || ({})
    readonly property var proxy: network.proxy || ({})
    readonly property var vpns: network.vpns || []

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.isNetwork ? qsTr("Network & internet") : qsTr("Bluetooth")
        subtitle: root.isNetwork
            ? qsTr("Connect over Wi‑Fi or Ethernet, troubleshoot issues, or add a VPN.")
            : qsTr("Headphones, mice, keyboards, and other wireless accessories.")
        resettable: true
        modifiedCount: root.app ? root.app.be.modifiedList(root.app.pageId).length : 0
    }

    // ==================== PAGE 1: NETWORK (Pairs) ====================
    Pairs {
        visible: root.isNetwork
        width: parent.width

        // Row 1 left: Airplane mode and diagnostics
        ASection {
            app: root.app; anchorId: "airplane"
            title: qsTr("Connection & diagnostics")
            Toggle {
                width: parent.width
                text: qsTr("Airplane mode")
                hint: qsTr("Turns off all wireless connections at once")
                on: !!root.network.airplane
                onToggled: {
                    var prev = !!root.network.airplane;
                    root.app.applyChange("network", "airplane", { enabled: !prev }, function() {
                        root.app.be.call("network", "airplane", { enabled: prev });
                    }, !prev ? qsTr("Airplane mode on") : qsTr("Airplane mode off"));
                }
            }
            FieldRow {
                text: qsTr("Why don't I have internet?")
                hint: root.app && root.app.be.netDiag ? (root.app.be.netDiag.summary || "") : qsTr("Checks router, network, and internet access")
                RoundButton {
                    size: 32; soft: true; icon: "refresh"
                    label: root.app && root.app.be.netDiagBusy ? qsTr("Checking…") : qsTr("Check")
                    onClicked: if (root.app && !root.app.be.netDiagBusy) root.app.be.runNetDiagnostic()
                }
            }
            Repeater {
                model: root.app && root.app.be.netDiag ? (root.app.be.netDiag.steps || []) : []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.title || ""
                    hint: modelData.detail || ""
                    VIcon { name: modelData.ok ? "check" : "close"; size: 16; color: modelData.ok ? Theme.accentText : Theme.danger }
                }
            }
        }

        // Row 1 right: Network options (DNS and proxy)
        ASection {
            app: root.app; anchorId: "dns"
            title: qsTr("Network options")
            PickRow {
                width: parent.width
                icon: "globe"
                text: qsTr("DNS servers")
                value: root.dns.preset === "cloudflare" ? "Cloudflare (1.1.1.1)" : root.dns.preset === "quad9" ? "Quad9 (9.9.9.9)" : root.dns.preset === "google" ? "Google (8.8.8.8)" : root.dns.preset === "custom" ? (root.dns.servers || []).join(", ") : qsTr("Automatic")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("Automatic (from router)"), on: !root.dns.preset || root.dns.preset === "auto", fn: function() { root.app.applyChange("network", "dns", { preset: "auto" }, null, qsTr("DNS set to automatic")); } },
                    { label: "Cloudflare (1.1.1.1)", on: root.dns.preset === "cloudflare", fn: function() { root.app.applyChange("network", "dns", { preset: "cloudflare" }, null, qsTr("Cloudflare applied")); } },
                    { label: "Quad9 (9.9.9.9)", on: root.dns.preset === "quad9", fn: function() { root.app.applyChange("network", "dns", { preset: "quad9" }, null, qsTr("Quad9 applied")); } },
                    { label: "Google (8.8.8.8)", on: root.dns.preset === "google", fn: function() { root.app.applyChange("network", "dns", { preset: "google" }, null, qsTr("Google applied")); } },
                    { label: qsTr("Custom…"), on: root.dns.preset === "custom", fn: () => root.app.openAddress("dns", root.dns.preset === "custom" ? (root.dns.servers || []).join(", ") : "") }
                ])
            }
            PickRow {
                width: parent.width
                icon: "tools"
                text: qsTr("Network proxy")
                value: root.proxy.mode === "manual" ? root.proxy.http || qsTr("Manual") : root.proxy.mode === "auto" ? qsTr("Automatic") : qsTr("None")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("None"), on: !root.proxy.mode || root.proxy.mode === "none", fn: function() { root.app.applyChange("network", "proxy", { mode: "none" }, null, qsTr("Proxy disabled")); } },
                    { label: qsTr("Manual"), on: root.proxy.mode === "manual", fn: () => root.app.openAddress("proxy", root.proxy.http || "") },
                    { label: qsTr("Automatic"), on: root.proxy.mode === "auto", fn: () => root.app.openAddress("pac", root.proxy.pacUrl || "") }
                ])
            }
        }

        // Fila 2 izquierda: Cable
        ASection {
            visible: root.eth.present !== false
            app: root.app; anchorId: "cable"
            title: qsTr("Wired")
            count: root.eth.connected ? qsTr("Connected", "device") : qsTr("Unplugged")
            FieldRow {
                text: root.eth.connected ? qsTr("Status") : qsTr("No cable connected")
                value: root.eth.connected ? (root.eth.speedMbps ? qsTr("%1 Mbps").arg(root.eth.speedMbps) : qsTr("Connected", "device")) : ""
            }
            FieldRow { visible: !!root.eth.connected && !!(root.eth.ip4 && root.eth.ip4.address); text: qsTr("IP address"); value: root.eth.ip4 ? root.eth.ip4.address || "" : "" }
            FieldRow { visible: !!root.eth.connected && !!(root.eth.ip4 && root.eth.ip4.gateway); text: qsTr("Router"); value: root.eth.ip4 ? root.eth.ip4.gateway || "" : "" }
            FieldRow { visible: !!root.eth.connected && !!root.eth.mac; text: qsTr("Hardware address"); value: root.eth.mac || "" }
        }

        // Fila 2 derecha: Red privada (VPN)
        ASection {
            app: root.app; anchorId: "vpn"
            title: qsTr("Private network")
            tools: [
                RoundButton {
                    size: 28; soft: true; icon: "plus"
                    label: root.slim ? qsTr("Import") : qsTr("Import file")
                    onClicked: root.app.chooser.open(qsTr("Choose VPN config file"), function(paths) {
                        if (paths && paths.length) root.app.applyChange("network", "vpn_import", { path: paths[0] }, null, qsTr("VPN added"));
                    })
                }
            ]
            FieldRow {
                visible: root.vpns.length === 0
                text: qsTr("No VPN connections")
                hint: qsTr("Import a file to add one")
            }
            Repeater {
                model: root.vpns
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name || modelData.id
                    hint: modelData.active ? qsTr("Connected") : qsTr("Disconnected")
                    RoundButton {
                        size: 30; soft: true
                        label: modelData.active ? qsTr("Disconnect") : qsTr("Connect")
                        onClicked: root.app.applyChange("network", "vpn_connect", { id: modelData.id, active: !modelData.active }, null, modelData.active ? qsTr("Disconnected") : qsTr("Connected"))
                    }
                    RoundButton {
                        size: 30; danger: true; icon: "trash"; tip: qsTr("Delete")
                        onClicked: root.app.applyChange("network", "vpn_forget", { id: modelData.id }, null, qsTr("Removed", "vpn"))
                    }
                }
            }
        }

        // Row 3 (full width if a Wi-Fi adapter is present): Wi-Fi
        ASection {
            visible: root.wifi.present !== false
            whole: true
            app: root.app; anchorId: "wifi"
            title: qsTr("Wi‑Fi")
            count: root.ssid
            tools: [
                RoundButton {
                    size: 28; soft: true; icon: "refresh"
                    label: root.slim ? "" : qsTr("Scan networks")
                    onClicked: root.app.be.call("network", "wifi_scan", {}, function() { root.app.toast.show(qsTr("Networks refreshed")); })
                }
            ]
            Toggle {
                width: parent.width
                text: qsTr("Wi‑Fi")
                hint: root.ssid ? qsTr("Connected to “%1”").arg(root.ssid) : qsTr("Nearby Wi‑Fi networks")
                on: !!root.wifi.enabled
                onToggled: {
                    var prev = !!root.wifi.enabled;
                    root.app.applyChange("network", "wifi_activate", { enabled: !prev }, function() {
                        root.app.be.call("network", "wifi_activate", { enabled: prev });
                    }, !prev ? qsTr("Wi‑Fi turned on") : qsTr("Wi‑Fi turned off"));
                }
            }
            FieldRow {
                visible: root.ssid !== ""
                text: qsTr("Current network")
                value: root.ssid
                RoundButton { size: 30; soft: true; icon: "grid"; label: qsTr("QR"); onClicked: root.app.showWifiQr(root.ssid) }
                RoundButton { size: 30; soft: true; icon: "close"; label: qsTr("Disconnect"); onClicked: root.app.applyChange("network", "wifi_disconnect", {}, null, qsTr("Wi‑Fi disconnected")) }
                RoundButton { size: 30; soft: true; icon: "plus"; label: qsTr("Hidden"); onClicked: root.app.openWifiConnect("", true) }
            }
            Repeater {
                model: root.wifi.enabled ? (root.wifi.networks || []) : []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.ssid || qsTr("Hidden network")
                    hint: modelData.connected ? qsTr("Connected · %1%").arg(modelData.strength || 0) : qsTr("Signal %1%").arg(modelData.strength || 0)
                    RoundButton {
                        visible: !modelData.connected
                        size: 30; soft: true; label: qsTr("Connect")
                        onClicked: {
                            if (modelData.saved || modelData.security === "open") root.app.applyChange("network", "wifi_connect", { ssid: modelData.ssid }, null, qsTr("Connected to “%1”").arg(modelData.ssid));
                            else root.app.openWifiConnect(modelData.ssid, false);
                        }
                    }
                    RoundButton {
                        visible: !!modelData.saved
                        size: 30; danger: true; icon: "trash"; tip: qsTr("Forget network")
                        onClicked: root.app.ask.confirm(qsTr("Forget “%1”").arg(modelData.ssid), qsTr("The saved password will be removed."), function() {
                            root.app.applyChange("network", "wifi_forget", { ssid: modelData.ssid }, null, qsTr("Network forgotten"));
                        }, qsTr("FORGET"))
                    }
                }
            }
        }
    }

    // ==================== PAGE 2: BLUETOOTH ====================
    Column {
        visible: !root.isNetwork
        width: parent.width
        spacing: 24

        Item {
            visible: root.bt.present === false
            width: parent.width; height: 300
            Blank {
                icon: "bluetooth"
                title: qsTr("Bluetooth unavailable")
                text: qsTr("This computer has no active Bluetooth adapter.")
            }
        }

        Item {
            visible: root.bt.present !== false && !root.bt.powered
            width: parent.width; height: 300
            Blank {
                icon: "bluetooth"
                title: qsTr("Bluetooth is off")
                text: qsTr("Turn it on to connect headphones, speakers, or controllers.")
                action: qsTr("Turn on Bluetooth")
                onClicked: root.app.applyChange("bluetooth", "activate", { enabled: true }, null, qsTr("Bluetooth turned on"))
            }
        }

        Pairs {
            visible: root.bt.present !== false && !!root.bt.powered
            width: parent.width

            ASection {
                app: root.app; anchorId: "list"
                title: qsTr("Status")
                Toggle {
                    width: parent.width
                    text: qsTr("Bluetooth")
                    hint: root.bt.alias ? qsTr("Adapter: %1").arg(root.bt.alias) : qsTr("Wireless accessories")
                    on: !!root.bt.powered
                    onToggled: root.app.applyChange("bluetooth", "activate", { enabled: false }, function() {
                        root.app.be.call("bluetooth", "activate", { enabled: true });
                    }, qsTr("Bluetooth turned off"))
                }
                Toggle {
                    width: parent.width
                    text: qsTr("Discoverable by other devices")
                    hint: qsTr("Allows nearby devices to discover this computer")
                    on: !!root.bt.discoverable
                    onToggled: root.app.applyChange("bluetooth", "visible", { enabled: !root.bt.discoverable }, null, qsTr("Discoverability updated"))
                }
            }

            ASection {
                title: qsTr("Devices")
                count: root.bt.devices && root.bt.devices.length ? String(root.bt.devices.length) : ""
                tools: [
                    RoundButton {
                        size: 28; soft: true; icon: "search"
                        label: root.bt.discovering ? qsTr("Stop") : qsTr("Search")
                        onClicked: root.app.applyChange("bluetooth", "search", { enabled: !root.bt.discovering }, null, "")
                    }
                ]
                FieldRow {
                    visible: !(root.bt.devices && root.bt.devices.length)
                    text: qsTr("No nearby devices")
                    hint: qsTr("Click “Scan” to find nearby accessories")
                }
                Repeater {
                    model: root.bt.devices || []
                    delegate: FieldRow {
                        required property var modelData
                        text: modelData.name || modelData.address
                        hint: modelData.battery !== null && modelData.battery !== undefined
                            ? qsTr("%1 · Battery %2%").arg(modelData.connected ? qsTr("Connected", "device") : modelData.paired ? qsTr("Paired") : qsTr("Available")).arg(modelData.battery)
                            : (modelData.connected ? qsTr("Connected", "device") : modelData.paired ? qsTr("Paired") : qsTr("Available"))
                        RoundButton {
                            size: 30; soft: true
                            label: modelData.connected ? qsTr("Disconnect") : qsTr("Connect")
                            onClicked: root.app.applyChange("bluetooth", modelData.connected ? "disconnect" : "connect", { id: modelData.id }, null, modelData.connected ? qsTr("Disconnected", "bluetooth") : qsTr("Connecting…"))
                        }
                        RoundButton {
                            visible: !!modelData.paired
                            size: 30; danger: true; icon: "trash"; tip: qsTr("Forget")
                            onClicked: root.app.applyChange("bluetooth", "forget", { id: modelData.id }, null, qsTr("Device forgotten"))
                        }
                    }
                }
            }
        }
    }
}
