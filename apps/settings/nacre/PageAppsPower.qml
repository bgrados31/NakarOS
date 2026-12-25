import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Pages 11, 12, 13, and 14 in Nacre: Apps, Battery & Power, Storage, and Printers.
// All migrated to Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows) and Segments { even: true }.
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property string pid: app ? app.pageId : "apps"
    readonly property var appsD: app && app.be && app.be.apps ? app.be.apps : ({})
    readonly property var en: app && app.be && app.be.power ? app.be.power : ({})
    readonly property var bat: en.battery || ({})
    readonly property var sp: app && app.be && app.be.space ? app.be.space : ({})
    readonly property var pr: app && app.be && app.be.printers ? app.be.printers : ({})

    property string powerTab: "ac"
    property string expandedAppId: ""
    property bool showSystemAutostart: false

    readonly property var defaultAppRows: {
        var defs = appsD.defaults || ({});
        var meta = [
            { key: "browser", label: qsTr("Web browser"), icon: "globe" },
            { key: "mail", label: qsTr("Email"), icon: "mail" },
            { key: "photos", label: qsTr("Photos & images"), icon: "image" },
            { key: "video", label: qsTr("Videos"), icon: "screenplay" },
            { key: "music", label: qsTr("Music & audio"), icon: "music" },
            { key: "pdf", label: qsTr("PDF documents"), icon: "docs" },
            { key: "files", label: qsTr("Folders & files"), icon: "folder" },
            { key: "terminal", label: qsTr("Terminal"), icon: "terminal" }
        ];
        return meta.map(function(m) {
            var d = defs[m.key] || ({});
            var cur = d.current || "";
            var opts = d.options || [];
            var curName = d.currentName || cur;
            if (!curName && opts.length) curName = opts[0].name || opts[0].id;
            return { key: m.key, label: m.label, icon: m.icon, current: cur, currentName: curName, currentIcon: d.currentIcon || "", options: opts };
        });
    }

    readonly property var visibleAutostart: (appsD.autostart || []).filter(function(a) { return !a.internal; })
    readonly property var internalAutostart: (appsD.autostart || []).filter(function(a) { return !!a.internal; })

    readonly property var spaceCatMeta: ({
        documents: { label: qsTr("Documents"), color: "#4da3ff" },
        photos: { label: qsTr("Pictures"), color: "#f59e0b" },
        videos: { label: qsTr("Videos"), color: "#ec4899" },
        music: { label: qsTr("Music"), color: "#a855f7" },
        downloads: { label: qsTr("Downloads"), color: "#10b981" },
        apps: { label: qsTr("Programs"), color: "#06b6d4" },
        trash: { label: qsTr("Trash"), color: "#ef4444" },
        caches: { label: qsTr("Temporary"), color: "#94a3b8" },
        generations: { label: qsTr("Previous versions"), color: "#64748b" }
    })

    readonly property var mainDisk: {
        var ds = sp.disks || [];
        var r = ds.length ? ds[0] : null;
        for (var i = 0; i < ds.length; i++) if (ds[i].mount === "/") r = ds[i];
        return r || ({ total: 0, free: 0 });
    }

    readonly property var nonZeroCategories: {
        var arr = sp.categories || (app ? app.be.spaceChunks : []) || [];
        return arr.filter(function(c) { return (Number(c.bytes) || 0) > 0; });
    }

    function fmtBytes(b) {
        var n = Number(b) || 0;
        if (n >= 1073741824) return qsTr("%1 GB").arg(Qt.locale().toString(n / 1073741824, "f", 1));
        if (n >= 1048576) return qsTr("%1 MB").arg(Qt.locale().toString(n / 1048576, "f", 0));
        if (n >= 1024) return qsTr("%1 KB").arg(Qt.locale().toString(n / 1024, "f", 0));
        return qsTr("%1 B").arg(n);
    }

    function minLabel(m) {
        var v = Number(m) || 0;
        if (v <= 0) return qsTr("Never");
        return v === 1 ? qsTr("1 minute") : qsTr("%1 minutes").arg(v);
    }

    function lidLabel(a) {
        if (a === "lock") return qsTr("Lock");
        if (a === "nothing") return qsTr("Do nothing");
        if (a === "hibernate") return qsTr("Hibernate");
        return qsTr("Sleep");
    }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.pid === "apps" ? qsTr("Applications")
            : root.pid === "power" ? (root.bat.present === false ? qsTr("Power") : qsTr("Battery & power"))
            : root.pid === "storage" ? qsTr("Storage")
            : qsTr("Printers")
        subtitle: root.pid === "apps"
            ? qsTr("Which app opens each file type, startup apps, and app permissions.")
            : root.pid === "power"
            ? qsTr("Performance, battery care, sleep, and automatic lock.")
            : root.pid === "storage"
            ? qsTr("Disk usage, safe cleanup, and health status of your drives.")
            : qsTr("Installed printers, test page, and queued jobs.")
        resettable: root.pid === "apps" || root.pid === "power"
        modifiedCount: root.app ? root.app.be.modifiedList(root.pid).length : 0
    }

    // ==================== PAGE 11: APPS (Pairs) ====================
    Pairs {
        visible: root.pid === "apps"
        width: parent.width

        ASection {
            app: root.app; anchorId: "defaults"
            title: qsTr("Default apps")
            Repeater {
                model: root.defaultAppRows
                delegate: PickRow {
                    required property var modelData
                    width: parent.width
                    icon: modelData.icon
                    text: modelData.label
                    value: modelData.currentName || qsTr("Not chosen")
                    onOpened: from => {
                        var opts = (modelData.options || []).slice(0, 16);
                        if (!opts.length) return;
                        root.app.openPick(from, opts.map(function(o) {
                            return {
                                label: o.name || o.id,
                                on: o.id === modelData.current,
                                fn: function() {
                                    root.app.applyChange("apps", "defaults", { "class": modelData.key, app: o.id }, null, qsTr("%1: %2").arg(modelData.label).arg(o.name || o.id), function() {
                                        root.app.be.loadArea("apps", true);
                                    });
                                }
                            };
                        }));
                    }
                }
            }
        }

        ASection {
            app: root.app; anchorId: "startup"
            stretch: root.visibleAutostart.length > 0 || root.showSystemAutostart
            title: qsTr("At startup")
            count: root.visibleAutostart.length ? String(root.visibleAutostart.length) : ""
            tools: [
                RoundButton {
                    visible: root.internalAutostart.length > 0
                    size: 28; soft: true; on: root.showSystemAutostart
                    label: root.showSystemAutostart ? qsTr("Hide system") : qsTr("Show system items")
                    onClicked: root.showSystemAutostart = !root.showSystemAutostart
                },
                RoundButton { size: 28; soft: true; icon: "plus"; label: qsTr("Add"); onClicked: root.app.openAddAutostart() }
            ]
            FieldRow {
                visible: root.visibleAutostart.length === 0
                text: qsTr("No startup apps added")
                hint: qsTr("Click “Add” to launch an app on sign-in")
            }
            Repeater {
                model: root.visibleAutostart
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name || modelData.id
                    AppBadge {
                        iconName: modelData.icon || ""
                        label: modelData.name || modelData.id
                        fallbackIcon: ""
                        size: 26
                    }
                    RoundButton {
                        size: 30; soft: true; on: modelData.enabled !== false
                        label: modelData.enabled !== false ? qsTr("Active") : qsTr("Paused")
                        onClicked: root.app.applyChange("apps", "startup", { id: modelData.id, enabled: modelData.enabled === false }, null, qsTr("Startup updated"), function() {
                            root.app.be.loadArea("apps", true);
                        })
                    }
                    RoundButton {
                        size: 30; danger: true; icon: "trash"; tip: qsTr("Remove from startup")
                        onClicked: root.app.applyChange("apps", "startup", { id: modelData.id, remove: true }, null, qsTr("Removed from startup"), function() {
                            root.app.be.loadArea("apps", true);
                        })
                    }
                }
            }
            Repeater {
                model: root.showSystemAutostart ? root.internalAutostart : []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name || modelData.id
                    value: qsTr("System-wide")
                }
            }
        }

        ASection {
            visible: !!(root.appsD.flatpaks && root.appsD.flatpaks.length)
            whole: true
            app: root.app; anchorId: "flatpak"
            title: qsTr("App permissions")
            count: root.appsD.flatpaks ? String(root.appsD.flatpaks.length) : ""
            Repeater {
                model: root.appsD.flatpaks || []
                delegate: Column {
                    required property var modelData
                    readonly property bool expanded: root.expandedAppId === modelData.id
                    readonly property var pData: root.app && root.app.be.flatpakPerms ? root.app.be.flatpakPerms[modelData.id] : null
                    width: parent.width
                    FieldRow {
                        text: modelData.name || modelData.id
                        hint: modelData.size ? qsTr("%1 · %2").arg(modelData.version || "").arg(modelData.size) : (modelData.version || "")
                        RoundButton {
                            size: 30; soft: true; on: expanded; label: qsTr("Permissions")
                            onClicked: {
                                root.expandedAppId = expanded ? "" : modelData.id;
                                if (!expanded) root.app.be.loadFlatpakPerms(modelData.id);
                            }
                        }
                        RoundButton {
                            size: 30; danger: true; icon: "trash"; tip: qsTr("Uninstall")
                            onClicked: root.app.ask.confirm(qsTr("Remove %1").arg(modelData.name || modelData.id), qsTr("This app will be uninstalled from your computer."), function() {
                                root.app.applyChange("apps", "remove", { id: modelData.id, source: "flatpak", confirm: true }, null, qsTr("%1 uninstalled").arg(modelData.name || modelData.id));
                            }, qsTr("REMOVE"))
                        }
                    }
                    Repeater {
                        model: expanded && pData ? (pData.permissions || []) : []
                        delegate: Toggle {
                            required property var modelData
                            width: parent.width
                            text: modelData.label || modelData.key
                            hint: modelData.description || ""
                            on: !!modelData.enabled
                            onToggled: root.app.be.setFlatpakPerm(parent.modelData.id, modelData.key, !modelData.enabled)
                        }
                    }
                }
            }
        }
    }

    // ==================== PAGE 12: BATTERY AND POWER (Pairs) ====================
    Pairs {
        visible: root.pid === "power"
        width: parent.width

        // Row 1 left: Profile and battery
        ASection {
            app: root.app; anchorId: "battery"
            title: root.bat.present ? qsTr("Battery & profile") : qsTr("Power profile")
            count: root.bat.present && root.bat.percent !== undefined ? qsTr("%1%").arg(Math.round(root.bat.percent)) : ""
            FieldRow {
                visible: !!root.bat.present
                text: {
                    var pct = Math.round(root.bat.percent || 0);
                    var mins = Number(root.bat.timeToEmptyMin || root.bat.timeToFullMin || 0);
                    var st = root.bat.status === "Charging" ? qsTr("Charging") : root.bat.status === "Full" ? qsTr("Fully charged") : qsTr("On battery");
                    if (mins >= 60) {
                        var h = Math.round(mins / 60);
                        return qsTr("%1% · %2 (about %3 h)").arg(pct).arg(st).arg(h);
                    }
                    if (mins > 0) return qsTr("%1% · %2 (%3 min)").arg(pct).arg(st).arg(Math.round(mins));
                    return qsTr("%1% · %2").arg(pct).arg(st);
                }
                value: root.bat.watts ? qsTr("%1 W").arg(Qt.locale().toString(Number(root.bat.watts), "f", 1)) : ""
                below: Rectangle {
                    width: parent.width; height: 10; radius: Theme.r(5)
                    color: Theme.creamA(0.12); clip: true
                    Rectangle {
                        height: parent.height; radius: Theme.r(5)
                        width: Math.max(8, Math.round(parent.width * Math.max(0, Math.min(1, (Number(root.bat.percent) || 0) / 100))))
                        color: (Number(root.bat.percent) || 0) <= 15 ? Theme.danger : Theme.red
                    }
                }
            }
            FieldRow {
                text: qsTr("Profile")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "power-saver", label: qsTr("Power saver") },
                        { id: "balanced", label: qsTr("Balanced") },
                        { id: "performance", label: qsTr("High") }
                    ]
                    current: root.en.profile || "balanced"
                    onPicked: id => root.app.applyChange("power", "apply", { profile: id }, null, qsTr("Power profile changed"))
                }
            }
            FieldRow {
                visible: !!root.bat.present && !!root.bat.health
                text: qsTr("Battery health")
                value: qsTr("%1%").arg(root.bat.health)
            }
            FieldRow {
                visible: !!root.bat.present && !!root.bat.cycles
                text: qsTr("Charge cycles")
                value: String(root.bat.cycles)
            }
            FieldRow {
                visible: !!root.bat.chargeLimitPresent
                text: qsTr("Charge limit")
                Segments {
                    even: true; pad: 8
                    options: ["60", "80", "90", "100"].map(function(v) { return { id: v, label: v + "%" }; })
                    current: String(root.bat.chargeLimit || 100)
                    onPicked: id => root.app.applyChange("power", "apply", { chargeLimit: Number(id) }, null, qsTr("Charge limit set to %1%").arg(id))
                }
            }
            FieldRow {
                visible: !!(root.bat.history24h && root.bat.history24h.length > 1)
                below: BatteryChart {
                    width: parent.width
                    height: 110
                    points: root.bat.history24h || []
                }
            }
        }

        // Row 1 right: Screen, sleep, and lock
        ASection {
            app: root.app; anchorId: "suspension"
            title: qsTr("Screen, sleep & lock")
            FieldRow {
                visible: !!root.bat.present
                text: qsTr("Status")
                Segments {
                    even: true; pad: 10
                    options: [
                        { id: "ac", label: qsTr("Plugged in") },
                        { id: "battery", label: qsTr("On battery") }
                    ]
                    current: root.powerTab
                    onPicked: id => root.powerTab = id
                }
            }
            PickRow {
                width: parent.width
                text: qsTr("Turn off screen after")
                readonly property var grp: root.powerTab === "battery" ? (root.en.battery || ({})) : (root.en.ac || ({}))
                value: root.minLabel(grp.screenOffMin)
                onOpened: from => root.app.openPick(from, [0, 3, 5, 10, 15, 30].map(function(m) {
                    return { label: root.minLabel(m), on: Number(grp.screenOffMin || 0) === m, fn: function() {
                        var p = {}; p[root.powerTab] = { screenOffMin: m };
                        root.app.applyChange("power", "apply", p, null, qsTr("Screen turn-off updated"));
                    }};
                }))
            }
            PickRow {
                width: parent.width
                text: qsTr("Put computer to sleep after")
                readonly property var grp: root.powerTab === "battery" ? (root.en.battery || ({})) : (root.en.ac || ({}))
                value: root.minLabel(grp.suspendMin)
                onOpened: from => root.app.openPick(from, [0, 10, 15, 30, 60].map(function(m) {
                    return { label: root.minLabel(m), on: Number(grp.suspendMin || 0) === m, fn: function() {
                        var p = {}; p[root.powerTab] = { suspendMin: m };
                        root.app.applyChange("power", "apply", p, null, qsTr("Automatic sleep updated"));
                    }};
                }))
            }
            PickRow {
                visible: !!root.bat.present
                width: parent.width
                text: qsTr("When closing the lid")
                readonly property var grp: root.powerTab === "battery" ? (root.en.battery || ({})) : (root.en.ac || ({}))
                value: root.lidLabel(grp.lidAction)
                onOpened: from => root.app.openPick(from, [
                    { id: "suspend", l: qsTr("Sleep") },
                    { id: "lock", l: qsTr("Lock") },
                    { id: "nothing", l: qsTr("Do nothing") }
                ].map(function(o) {
                    return { label: o.l, on: (grp.lidAction || "suspend") === o.id, fn: function() {
                        var p = {}; p[root.powerTab] = { lidAction: o.id };
                        root.app.applyChange("power", "apply", p, null, qsTr("Lid close action updated"));
                    }};
                }))
            }
            PickRow {
                width: parent.width
                icon: "lock"
                text: qsTr("Lock screen after")
                value: root.minLabel(root.en.lockMin)
                onOpened: from => root.app.openPick(from, [0, 1, 3, 5, 10, 15, 30].map(function(m) {
                    return { label: root.minLabel(m), on: Number(root.en.lockMin || 0) === m, fn: function() {
                        root.app.applyChange("power", "apply", { lockMin: m }, null, qsTr("Lock timeout updated"));
                    }};
                }))
            }
            Toggle {
                width: parent.width
                text: qsTr("Require password on wake")
                on: root.en.lockOnSuspend !== false
                onToggled: root.app.applyChange("power", "apply", { lockOnSuspend: root.en.lockOnSuspend === false }, null, qsTr("Lock on wake updated"))
            }
        }
    }

    // ==================== PAGE 13: STORAGE (Pairs) ====================
    Pairs {
        visible: root.pid === "storage"
        width: parent.width

        ASection {
            whole: true
            app: root.app; anchorId: "usage"
            title: qsTr("Disk usage")
            count: root.mainDisk.total > 0 ? qsTr("%1 free of %2").arg(root.fmtBytes(root.mainDisk.free)).arg(root.fmtBytes(root.mainDisk.total)) : ""
            tools: [
                RoundButton {
                    size: 28; soft: true; icon: root.app && root.app.be.spaceScanning ? "close" : "refresh"
                    label: root.app && root.app.be.spaceScanning ? qsTr("Cancel") : qsTr("Analyze")
                    onClicked: {
                        if (root.app.be.spaceScanning) root.app.be.cancelSpaceScan();
                        else root.app.be.loadArea("space", true);
                    }
                }
            ]
            // Color-coded proportion bar with legend
            FieldRow {
                below: Column {
                    width: parent.width; spacing: 12
                    Rectangle {
                        width: parent.width; height: 14; radius: Theme.r(7)
                        color: Theme.creamA(0.10); clip: true
                        readonly property real tot: Math.max(1, Number(root.mainDisk.total) || 1)
                        readonly property real used: Math.max(0, tot - (Number(root.mainDisk.free) || 0))
                        Row {
                            anchors.fill: parent
                            Repeater {
                                model: root.nonZeroCategories
                                delegate: Rectangle {
                                    required property var modelData
                                    readonly property var m: root.spaceCatMeta[modelData.key] || ({ color: Theme.red })
                                    height: parent.height
                                    width: Math.max(4, Math.round((Number(modelData.bytes) || 0) / parent.parent.tot * parent.width))
                                    color: m.color
                                }
                            }
                            Rectangle {
                                height: parent.height
                                readonly property real catSum: root.nonZeroCategories.reduce(function(a, c) { return a + (Number(c.bytes) || 0); }, 0)
                                readonly property real sysBytes: Math.max(0, parent.parent.used - catSum)
                                width: Math.round(sysBytes / parent.parent.tot * parent.width)
                                color: Theme.creamA(0.32)
                            }
                        }
                    }
                    Flow {
                        width: parent.width; spacing: 14
                        Repeater {
                            model: root.nonZeroCategories
                            delegate: Row {
                                required property var modelData
                                readonly property var m: root.spaceCatMeta[modelData.key] || ({ label: modelData.key, color: Theme.red })
                                spacing: 6
                                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 10; height: 10; radius: Theme.r(5); color: m.color }
                                Say { anchors.verticalCenter: parent.verticalCenter; size: 12; text: qsTr("%1 · %2").arg(m.label).arg(root.fmtBytes(modelData.bytes)) }
                            }
                        }
                        Row {
                            visible: root.mainDisk.total > 0
                            spacing: 6
                            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 10; height: 10; radius: Theme.r(5); color: Theme.creamA(0.32) }
                            Say {
                                anchors.verticalCenter: parent.verticalCenter; size: 12
                                readonly property real used: Math.max(0, (Number(root.mainDisk.total) || 0) - (Number(root.mainDisk.free) || 0))
                                readonly property real catSum: root.nonZeroCategories.reduce(function(a, c) { return a + (Number(c.bytes) || 0); }, 0)
                                text: qsTr("System & other · %1").arg(root.fmtBytes(Math.max(0, used - catSum)))
                            }
                        }
                        Row {
                            visible: root.mainDisk.total > 0
                            spacing: 6
                            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 10; height: 10; radius: Theme.r(5); color: Theme.creamA(0.12) }
                            Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12; text: qsTr("Free · %1").arg(root.fmtBytes(root.mainDisk.free)) }
                        }
                    }
                }
            }
        }

        ASection {
            app: root.app; anchorId: "cleanup"
            title: qsTr("Safe cleanup")
            Repeater {
                model: [
                    { id: "trash", title: qsTr("Trash"), hint: qsTr("Files moved to Trash") },
                    { id: "thumbnails", title: qsTr("Thumbnails"), hint: qsTr("Previews that regenerate automatically") },
                    { id: "caches", title: qsTr("Temporary files"), hint: qsTr("Caches without touching your personal files") }
                ]
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.title
                    hint: modelData.hint
                    RoundButton {
                        size: 30; soft: true; label: qsTr("Clean")
                        onClicked: root.app.ask.confirm(qsTr("Clean %1").arg(modelData.title.toLowerCase()), modelData.hint, function() {
                            root.app.applyChange("space", "clean", { targets: [modelData.id] }, null, qsTr("%1 cleared").arg(modelData.title), function() {
                                root.app.be.loadArea("space", true);
                            });
                        }, qsTr("CLEAN"))
                    }
                }
            }
        }

        ASection {
            app: root.app; anchorId: "disks"
            title: qsTr("Drive health")
            FieldRow {
                visible: !(root.sp.drives && root.sp.drives.length)
                text: qsTr("No health data")
                hint: qsTr("Current drives do not report health data")
            }
            Repeater {
                model: root.sp.drives || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.model || qsTr("Storage drive")
                    hint: modelData.tempC ? qsTr("%1 · %2 °C").arg(root.fmtBytes(modelData.size)).arg(modelData.tempC) : root.fmtBytes(modelData.size)
                    value: modelData.health === "good" ? qsTr("Healthy") : qsTr("Needs a look")
                }
            }
        }
    }

    // ==================== PAGE 14: PRINTERS ====================
    Column {
        visible: root.pid === "printers"
        width: parent.width
        spacing: 24

        Item {
            visible: root.pr.present === false || !(root.pr.printers && root.pr.printers.length)
            width: parent.width; height: 300
            Blank {
                icon: "printer"
                title: root.pr.present === false ? qsTr("Printing service is stopped") : qsTr("No printers set up")
                text: root.pr.present === false
                    ? qsTr("Start it to find and set up printers on this computer.")
                    : qsTr("Add a network or wired printer to start printing.")
                action: root.pr.present === false ? qsTr("Start printing service") : qsTr("Add printer")
                onClicked: {
                    if (root.pr.present === false) {
                        root.app.applyChange("printers", "start", {}, null, qsTr("Printing service started"), function() {
                            root.app.be.loadArea("printers", true);
                        });
                    } else {
                        root.app.openAddPrinter();
                    }
                }
            }
        }

        Pairs {
            visible: root.pr.present !== false && !!(root.pr.printers && root.pr.printers.length)
            width: parent.width

            ASection {
                app: root.app; anchorId: "list"
                title: qsTr("Printers")
                tools: [
                    RoundButton { size: 28; soft: true; icon: "plus"; label: qsTr("Add"); onClicked: root.app.openAddPrinter() }
                ]
                Repeater {
                    model: root.pr.printers || []
                    delegate: FieldRow {
                        required property var modelData
                        text: modelData.default ? qsTr("%1 (default)").arg(modelData.name) : modelData.name
                        hint: modelData.state === "paused" ? qsTr("Paused") : qsTr("Ready")
                        RoundButton { visible: !modelData.default; size: 30; soft: true; icon: "check"; tip: qsTr("Use by default"); onClicked: root.app.applyChange("printers", "default", { name: modelData.name }, null, qsTr("Default printer changed")) }
                        RoundButton { size: 30; soft: true; label: qsTr("Test"); onClicked: root.app.applyChange("printers", "probe", { name: modelData.name }, null, qsTr("Test page sent")) }
                        RoundButton { size: 30; soft: true; icon: modelData.state === "paused" ? "play" : "pause"; tip: modelData.state === "paused" ? qsTr("Resume") : qsTr("Pause"); onClicked: root.app.applyChange("printers", "pause", { name: modelData.name, paused: modelData.state !== "paused" }, null, qsTr("Status updated")) }
                        RoundButton { size: 30; danger: true; icon: "trash"; tip: qsTr("Remove"); onClicked: root.app.ask.confirm(qsTr("Remove %1").arg(modelData.name), qsTr("This printer will be removed."), function() { root.app.applyChange("printers", "remove", { name: modelData.name }, null, qsTr("Printer removed")); }, qsTr("REMOVE")) }
                    }
                }
            }

            ASection {
                title: qsTr("Print queue")
                FieldRow {
                    visible: !(root.pr.jobs && root.pr.jobs.length)
                    text: qsTr("Queue empty")
                    hint: qsTr("No pending documents")
                }
                Repeater {
                    model: root.pr.jobs || []
                    delegate: FieldRow {
                        required property var modelData
                        text: modelData.title || modelData.id
                        RoundButton { size: 28; danger: true; icon: "close"; tip: qsTr("Cancel"); onClicked: root.app.applyChange("printers", "cancel_job", { id: modelData.id }, null, qsTr("Job canceled")) }
                    }
                }
            }
        }
    }
}
