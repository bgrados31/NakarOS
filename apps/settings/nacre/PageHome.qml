import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Index

// Home page: computer header with editable name, real notifications (only 1 filled button),
// At a glance (8 useful cards including wallpaper thumbnail), Starred items, and Recently changed.
Column {
    id: home
    property var app: null
    property bool slim: false
    property bool low: false
    property bool renaming: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property var summary: app && app.be && app.be.startup ? app.be.startup : ({})
    readonly property var alerts: summary.alerts || []
    readonly property var machine: summary.machine || ({})
    readonly property var network: summary.network || ({})
    readonly property var bt: summary.bluetooth || ({})
    readonly property var son: summary.sound || ({})
    readonly property var en: summary.power || ({})
    readonly property var bat: en.battery || ({})
    readonly property var ap: app && app.be && app.be.appearance ? app.be.appearance : ({})
    readonly property var sis: app && app.be && app.be.system ? app.be.system : ({})
    readonly property var recents: app && app.recentChanges ? app.recentChanges : []

    Columns {
        id: grid
        width: home.width
        want: 195
        least: 1
        count: 8
    }

    Columns {
        id: alertGrid
        width: home.width
        want: 360
        least: 1
        count: home.alerts.length
    }

    function fmtGb(bytes) {
        if (!bytes || bytes <= 0) return "";
        return qsTr("%1 GB").arg(Qt.locale().toString(bytes / 1073741824, "f", 1));
    }

    function connectedCountText(n) {
        return n === 1 ? qsTr("1 connected") : qsTr("%1 connected").arg(n);
    }

    function diskFreeText() {
        var ds = home.machine.disks || [];
        var rootD = ds.length ? ds[0] : null;
        for (var i = 0; i < ds.length; i++) if (ds[i].mount === "/") rootD = ds[i];
        if (rootD && rootD.free) return qsTr("%1 free").arg(fmtGb(rootD.free));
        return qsTr("Drives & space");
    }

    function soundText() {
        if (home.son.muted) return qsTr("Muted");
        var dev = home.son.outputName || home.son.device || "";
        var vol = home.son.volume !== undefined ? qsTr("%1%").arg(Math.round((home.son.volume || 0) * 100)) : "";
        if (dev && vol) return qsTr("%1 · %2").arg(dev).arg(vol);
        if (vol) return qsTr("Speakers · %1").arg(vol);
        if (dev) return dev;
        return qsTr("Speakers");
    }

    function batteryText() {
        if (!home.bat || !home.bat.present) return qsTr("AC power");
        var pct = Math.round(home.bat.percent || 0);
        var st = home.bat.status === "Charging" ? qsTr("Charging") : home.bat.status === "Full" ? qsTr("Full") : qsTr("On battery");
        return qsTr("%1% · %2").arg(pct).arg(st);
    }

    function updatesText() {
        var n = (home.sis.flatpakUpdates || []).length + (home.sis.systemUpdate ? 1 : 0);
        if (n > 0) return n === 1 ? qsTr("1 pending") : qsTr("%1 pending").arg(n);
        return qsTr("Up to date");
    }

    // ---- Computer header (editable name, battery, disk, version) ----
    Slab {
        width: parent.width
        implicitHeight: heroCol.implicitHeight + 36
        Column {
            id: heroCol
            x: 18; y: 18; width: parent.width - 36
            spacing: 12

            Row {
                width: parent.width
                spacing: 12
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 44; height: 44; radius: Theme.r(14)
                    color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                    VIcon { anchors.centerIn: parent; name: "desktop"; size: 22; color: Theme.accentText }
                }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(80, parent.width - 56 - (home.renaming ? 0 : renameBtn.width + 12))
                    spacing: 2
                    Say {
                        width: parent.width
                        title: true
                        size: home.slim ? 20 : 24
                        text: home.machine.hostname || "NakarOS"
                    }
                    Say {
                        width: parent.width
                        quiet: true
                        size: 13
                        text: {
                            var parts = ["NakarOS"];
                            if (home.machine.cpu) parts.push(home.machine.cpu);
                            if (home.machine.ramMb) parts.push(qsTr("%1 GB memory").arg(Qt.locale().toString(Math.round(home.machine.ramMb / 102.4) / 10, "f", 1)));
                            return parts.join(" · ");
                        }
                    }
                }
                RoundButton {
                    id: renameBtn
                    visible: !home.renaming
                    anchors.verticalCenter: parent.verticalCenter
                    size: 34; soft: true; icon: "pencil"
                    label: home.slim ? "" : qsTr("Rename")
                    onClicked: { home.renaming = true; hostEdit.text = home.machine.hostname || ""; }
                }
            }

            Row {
                visible: home.renaming
                width: parent.width
                spacing: 8
                TextField {
                    id: hostEdit
                    width: Math.max(120, parent.width - saveHostBtn.width - cancelHostBtn.width - 16)
                    hint: qsTr("Computer name")
                }
                RoundButton {
                    id: saveHostBtn; size: 34; filled: true; label: qsTr("Save")
                    onClicked: {
                        var h = hostEdit.text.trim();
                        if (h) home.app.applyChange("machine", "rename", { hostname: h }, null, qsTr("Computer name updated"));
                        home.renaming = false;
                    }
                }
                RoundButton {
                    id: cancelHostBtn; size: 34; soft: true; label: qsTr("Cancel")
                    onClicked: home.renaming = false
                }
            }

            Flow {
                width: parent.width
                spacing: 16
                Row {
                    visible: !!(home.bat && home.bat.present)
                    spacing: 6
                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: "battery"; size: 14; color: Theme.muted }
                    Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12.5; text: home.batteryText() }
                }
                Row {
                    spacing: 6
                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: "drive"; size: 14; color: Theme.muted }
                    Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12.5; text: home.diskFreeText() }
                }
                Row {
                    spacing: 6
                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: "refresh"; size: 14; color: Theme.muted }
                    Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12.5; text: qsTr("Updates: %1").arg(home.updatesText()) }
                }
            }
        }
    }

    // ---- Real notifications (only the first notification has a filled button) ----
    Column {
        visible: home.alerts.length > 0
        width: parent.width
        spacing: 0

        SectionHead {
            width: parent.width
            text: qsTr("Needs attention")
            count: String(home.alerts.length)
        }

        Item {
            width: parent.width
            readonly property int cardH: home.width < 460 ? 124 : 84
            height: alertGrid.tall(home.alerts.length, cardH, 1)

            Repeater {
                model: home.alerts
                delegate: Card {
                    required property var modelData
                    required property int index
                    readonly property bool stacked: width < 400
                    x: alertGrid.cellX(index, 1)
                    y: alertGrid.cellY(index, parent.cardH, 1)
                    width: alertGrid.w
                    height: parent.cardH
                    slim: home.slim

                    Column {
                        width: parent.width
                        spacing: 10
                        Row {
                            width: parent.width
                            spacing: 12
                            VIcon {
                                anchors.verticalCenter: parent.verticalCenter
                                name: modelData.level === "danger" ? "triangle" : "info"
                                size: 20
                                color: modelData.level === "danger" ? Theme.danger : Theme.accentText
                            }
                            Column {
                                anchors.verticalCenter: parent.verticalCenter
                                width: Math.max(80, parent.width - 20 - 12 - (stacked ? 0 : (fixBtnInline.width + 12)))
                                spacing: 2
                                Say { width: parent.width; size: 14; strong: 620; text: modelData.title || "" }
                                Say { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 2; quiet: true; size: 12; text: modelData.detail || "" }
                            }
                            RoundButton {
                                id: fixBtnInline
                                visible: !stacked
                                anchors.verticalCenter: parent.verticalCenter
                                size: 34
                                filled: index === 0
                                soft: index > 0
                                label: modelData.actionLabel || qsTr("Open")
                                onClicked: home.app.openTarget(modelData.target || "startup")
                            }
                        }
                        RoundButton {
                            visible: stacked
                            size: 32
                            filled: index === 0
                            soft: index > 0
                            label: modelData.actionLabel || qsTr("Open")
                            onClicked: home.app.openTarget(modelData.target || "startup")
                        }
                    }
                }
            }
        }
    }

    // ---- Status at a glance (8 useful cards) ----
    Column {
        width: parent.width
        spacing: 0

        SectionHead { width: parent.width; text: qsTr("At a glance") }

        Item {
            id: glanceWrap
            width: parent.width
            readonly property var cards: [
                {
                    page: "network", icon: "wifi", title: qsTr("Network"),
                    value: home.network.airplane ? qsTr("Airplane mode") : (home.network.connected ? (home.network.name || qsTr("Connected", "device")) : qsTr("Not connected")),
                    active: !!home.network.connected && !home.network.airplane,
                    thumb: ""
                },
                {
                    page: "bluetooth", icon: "bluetooth", title: qsTr("Bluetooth"),
                    value: home.bt.present === false ? qsTr("Unavailable") : (home.bt.powered ? (home.bt.connectedCount > 0 ? home.connectedCountText(home.bt.connectedCount) : qsTr("Enabled")) : qsTr("Disabled")),
                    active: !!home.bt.powered,
                    thumb: ""
                },
                {
                    page: "screens", icon: "desktop", title: qsTr("Displays"),
                    value: home.summary.brightness && home.summary.brightness.present ? qsTr("Brightness %1%").arg(Math.round(home.summary.brightness.percent || 0)) : qsTr("Displays & light"),
                    active: true,
                    thumb: ""
                },
                {
                    page: "sound", icon: "speaker", title: qsTr("Sound"),
                    value: home.soundText(),
                    active: !home.son.muted,
                    thumb: ""
                },
                {
                    page: "power", icon: "battery", title: qsTr("Battery"),
                    value: home.batteryText(),
                    active: true,
                    thumb: ""
                },
                {
                    page: "storage", icon: "drive", title: qsTr("Storage"),
                    value: home.diskFreeText(),
                    active: true,
                    thumb: ""
                },
                {
                    page: "system", icon: "refresh", title: qsTr("Updates"),
                    value: home.updatesText(),
                    active: true,
                    thumb: ""
                },
                {
                    page: "appearance", icon: "palette", title: qsTr("Wallpaper & theme"),
                    value: Theme.dark ? qsTr("Dark mode") : qsTr("Light mode"),
                    active: true,
                    thumb: home.ap.wallpaper ? ("file://" + home.ap.wallpaper) : ""
                }
            ]
            height: grid.tall(cards.length, 68, 1)

            Repeater {
                model: glanceWrap.cards
                delegate: Card {
                    required property var modelData
                    required property int index
                    x: grid.cellX(index, 1)
                    y: grid.cellY(index, 68, 1)
                    width: grid.w
                    height: 68
                    slim: home.slim
                    interactive: true
                    onClicked: home.app.go(modelData.page, "", true)

                    Row {
                        width: parent.width
                        spacing: 12
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 36; height: 36; radius: Theme.r(12)
                            clip: true
                            color: modelData.active ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14) : Theme.creamA(0.08)
                            Image {
                                visible: modelData.thumb !== ""
                                anchors.fill: parent
                                source: modelData.thumb
                                fillMode: Image.PreserveAspectCrop
                                asynchronous: true
                            }
                            VIcon {
                                visible: modelData.thumb === ""
                                anchors.centerIn: parent
                                name: modelData.icon
                                size: 18
                                color: modelData.active ? Theme.accentText : Theme.muted
                            }
                        }
                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.max(40, parent.width - 48)
                            spacing: 2
                            Say { width: parent.width; size: 13; strong: 620; text: modelData.title }
                            Say { width: parent.width; quiet: true; size: 12; text: modelData.value }
                        }
                    }
                }
            }
        }
    }

    // ---- Starred ----
    Column {
        width: parent.width
        spacing: 0

        SectionHead {
            width: parent.width
            text: qsTr("Pinned", "items")
            count: home.app && home.app.pinnedPages && home.app.pinnedPages.length > 0 ? String(home.app.pinnedPages.length) : ""
        }

        Say {
            visible: !home.app || !home.app.pinnedPages || home.app.pinnedPages.length === 0
            width: parent.width
            quiet: true
            size: 13
            text: qsTr("Click the star on any page to keep it handy here.")
        }

        Item {
            visible: home.app && home.app.pinnedPages && home.app.pinnedPages.length > 0
            width: parent.width
            readonly property var list: home.app ? home.app.pinnedPages : []
            height: grid.tall(list.length, 54, 1)

            Repeater {
                model: parent.list
                delegate: Card {
                    required property var modelData
                    required property int index
                    readonly property var meta: Pages.byId(modelData)
                    x: grid.cellX(index, 1)
                    y: grid.cellY(index, 54, 1)
                    width: grid.w
                    height: 54
                    slim: home.slim
                    interactive: true
                    onClicked: home.app.go(meta.id, "", true)

                    Row {
                        width: parent.width
                        spacing: 12
                        VIcon { anchors.verticalCenter: parent.verticalCenter; name: meta.icon; size: 18; color: Theme.accentText }
                        Say { anchors.verticalCenter: parent.verticalCenter; width: Math.max(40, parent.width - 30); size: 13; strong: 600; text: Pages.displayTitle(meta, home.app.be.hw) }
                    }
                }
            }
        }
    }

    // ---- Recently changed ----
    Column {
        visible: home.recents.length > 0
        width: parent.width
        spacing: 0

        SectionHead { width: parent.width; text: qsTr("Recently changed") }

        Card {
            slim: home.slim
            Repeater {
                model: home.recents
                delegate: Item {
                    required property var modelData
                    x: -8
                    width: parent.width + 16
                    height: 36
                    Rectangle {
                        anchors.fill: parent; radius: Theme.r(10)
                        color: rcMa.containsMouse ? Theme.creamA(0.06) : "transparent"
                    }
                    Row {
                        anchors.left: parent.left; anchors.right: parent.right
                        anchors.leftMargin: 8; anchors.rightMargin: 8
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 12
                        VIcon { anchors.verticalCenter: parent.verticalCenter; name: Pages.byId(modelData.page).icon; size: 16; color: Theme.accentText }
                        Say { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 48; size: 13; strong: 550; text: modelData.label || "" }
                        VIcon { anchors.verticalCenter: parent.verticalCenter; name: "chev"; size: 14; color: Theme.muted }
                    }
                    MouseArea {
                        id: rcMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: home.app.go(modelData.page, modelData.anchor || "", true)
                    }
                }
            }
        }
    }
}
