import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Pages 3 and 4 in Nacre: Displays and Sound using Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows).
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property bool isDisplays: !app || app.pageId === "screens"
    readonly property var disp: app && app.be && app.be.screens ? app.be.screens : ({})
    readonly property var outputs: disp.outputs || []
    readonly property var night: disp.nightlight || ({})
    readonly property var bright: disp.brightness || ({})
    readonly property var snd: app && app.be && app.be.sound ? app.be.sound : ({})

    property string selectedOut: ""
    property var draftOutputs: []
    property bool dirtyDisplays: false
    property real micLevel: 0.0
    property bool testingMic: false

    onOutputsChanged: {
        draftOutputs = JSON.parse(JSON.stringify(outputs || []));
        dirtyDisplays = false;
        if (outputs && outputs.length) {
            var found = false;
            for (var i = 0; i < outputs.length; i++) if (outputs[i].name === selectedOut) found = true;
            if (!found) selectedOut = outputs[0].name;
        }
    }

    readonly property var selObj: {
        var arr = draftOutputs || [];
        for (var i = 0; i < arr.length; i++) if (arr[i].name === selectedOut) return arr[i];
        return arr.length ? arr[0] : null;
    }

    function patchSelected(fn) {
        var arr = JSON.parse(JSON.stringify(draftOutputs || []));
        for (var i = 0; i < arr.length; i++) {
            if (arr[i].name === selectedOut) {
                fn(arr[i], arr);
                break;
            }
        }
        draftOutputs = arr;
        dirtyDisplays = true;
    }

    function displayTitle(o) {
        if (!o) return qsTr("Display");
        var n = String(o.name || "");
        if (/^(eDP|LVDS|DSI)/i.test(n)) return qsTr("Built-in display");
        var bm = ((o.brand || "") + " " + (o.model || "")).trim();
        if (bm) return bm;
        return qsTr("External display");
    }

    function modeLabel(o) {
        if (!o || !o.modes) return "—";
        for (var i = 0; i < o.modes.length; i++) {
            if (o.modes[i].id === o.currentModeId || o.modes[i].current) {
                return qsTr("%1×%2 · %3 Hz").arg(o.modes[i].w).arg(o.modes[i].h).arg(Math.round(o.modes[i].hz));
            }
        }
        return qsTr("Automatic", "display");
    }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.isDisplays ? qsTr("Displays") : qsTr("Sound")
        subtitle: root.isDisplays
            ? qsTr("Arrange monitors, adjust scaling, night light, and brightness.")
            : qsTr("Choose your output device, adjust the microphone, and set volume per app.")
        resettable: true
        modifiedCount: root.app ? root.app.be.modifiedList(root.app.pageId).length : 0
    }

    // ==================== PAGE 3: DISPLAYS (Pairs) ====================
    Pairs {
        visible: root.isDisplays
        width: parent.width

        // Row 1 (full width): Interactive monitor layout
        ASection {
            whole: true
            app: root.app; anchorId: "monitors"
            title: qsTr("Monitor arrangement")
            count: root.dirtyDisplays ? qsTr("Unapplied") : ""
            tools: [
                RoundButton {
                    visible: root.dirtyDisplays
                    size: 28; filled: true; icon: "check"; label: qsTr("Apply changes")
                    onClicked: if (root.dirtyDisplays) root.app.applyDisplays(root.draftOutputs)
                }
            ]
            FieldRow {
                below: MonitorCanvas {
                    width: parent.width
                    height: root.low ? 156 : 196
                    outputs: root.draftOutputs
                    selected: root.selectedOut
                    onPicked: name => root.selectedOut = name
                    onMoved: (name, nx, ny) => {
                        root.selectedOut = name;
                        root.patchSelected(function(o) { o.x = nx; o.y = ny; });
                    }
                }
            }
        }

        // Fila 2 izquierda: Monitor seleccionado
        ASection {
            visible: !!root.selObj
            title: root.displayTitle(root.selObj)
            count: root.selObj ? (root.selObj.name || "") : ""
            Toggle {
                width: parent.width
                visible: root.draftOutputs.length > 1
                text: qsTr("Display enabled")
                on: root.selObj ? root.selObj.enabled !== false : true
                onToggled: root.patchSelected(function(o) { o.enabled = (o.enabled === false); })
            }
            Toggle {
                width: parent.width
                visible: root.draftOutputs.length > 1
                text: qsTr("Primary display")
                hint: qsTr("Shows the top bar and dock")
                on: !!(root.selObj && root.selObj.primary)
                onToggled: root.patchSelected(function(o, all) {
                    for (var j = 0; j < all.length; j++) all[j].primary = (all[j].name === o.name);
                })
            }
            PickRow {
                width: parent.width
                icon: "desktop"
                text: qsTr("Resolution & refresh rate")
                value: root.modeLabel(root.selObj)
                onOpened: from => {
                    if (!root.selObj || !root.selObj.modes) return;
                    var items = root.selObj.modes.slice(0, 14).map(function(m) {
                        var lbl = qsTr("%1×%2 · %3 Hz").arg(m.w).arg(m.h).arg(Math.round(m.hz));
                        return {
                            label: m.preferred ? qsTr("%1 (recommended)").arg(lbl) : lbl,
                            on: m.id === root.selObj.currentModeId,
                            fn: function() { root.patchSelected(function(o) { o.currentModeId = m.id; }); }
                        };
                    });
                    root.app.openPick(from, items);
                }
            }
            FieldRow {
                text: qsTr("Scale")
                Segments {
                    even: true; pad: 8
                    options: ["100", "125", "150", "175", "200"].map(function(s) { return { id: s, label: s + "%" }; })
                    current: String(root.selObj ? Math.round((Number(root.selObj.scale) || 1) * 100) : 100)
                    onPicked: id => root.patchSelected(function(o) { o.scale = Number(id) / 100; })
                }
            }
            FieldRow {
                text: qsTr("Rotation")
                Segments {
                    even: true; pad: 10
                    options: ["0", "90", "180", "270"].map(function(g) { return { id: g, label: g + "°" }; })
                    current: String(root.selObj ? (root.selObj.rotation || 0) : 0)
                    onPicked: id => root.patchSelected(function(o) { o.rotation = Number(id); })
                }
            }
        }

        // Row 2 right: Brightness and night light
        ASection {
            app: root.app; anchorId: "lighting"
            title: qsTr("Brightness & night light")
            FieldRow {
                visible: !!(root.bright && root.bright.present)
                text: qsTr("Brightness")
                value: qsTr("%1%").arg(Math.round(root.bright.percent || 0))
                Vessel {
                    width: 140
                    value: Math.max(0.05, Math.min(1, (Number(root.bright.percent) || 50) / 100))
                    live: false
                    onMoved: v => root.app.applyChange("screens", "brightness", { percent: Math.round(v * 100) }, null, qsTr("Brightness set to %1%").arg(Math.round(v * 100)))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Night light")
                hint: qsTr("Warmer tone to ease eye strain")
                on: !!root.night.on
                onToggled: {
                    var prev = !!root.night.on;
                    root.app.applyChange("screens", "lighting", { on: !prev }, function() {
                        root.app.be.call("screens", "lighting", { on: prev });
                    }, !prev ? qsTr("Night light turned on") : qsTr("Night light turned off"));
                }
            }
            FieldRow {
                visible: !!root.night.on
                text: qsTr("Warmth")
                value: qsTr("%1 · %2 K").arg(warmth.kelvin >= 5000 ? qsTr("Soft") : warmth.kelvin >= 3700 ? qsTr("Warm") : qsTr("Very warm")).arg(warmth.kelvin)
                Vessel {
                    id: warmth
                    // To the right, warmer. The whole screen shows it while it moves, even by day
                    readonly property int kelvin: Math.round((6000 - shown * 3500) / 100) * 100
                    property int seen: 0
                    function save(k) {
                        root.app.applyChange("screens", "lighting", { temperature: k }, null, qsTr("Night light: %1 K").arg(k), () => root.app.be.call("screens", "lighting_preview", { stop: true }));
                    }
                    Accessible.role: Accessible.Slider; Accessible.name: qsTr("Warmth")
                    width: 140
                    value: Math.max(0, Math.min(1, (6000 - (Number(root.night.temperature) || 4500)) / 3500))
                    onMoved: v => { if (!dragging) save(Math.round((6000 - v * 3500) / 100) * 100); }
                    onReleased: { calm.stop(); save(kelvin); }
                    Timer {
                        id: calm
                        interval: 90; repeat: true; running: warmth.dragging; triggeredOnStart: true
                        onTriggered: if (warmth.seen !== warmth.kelvin) { warmth.seen = warmth.kelvin; root.app.be.call("screens", "lighting_preview", { temperature: warmth.kelvin }); }
                        onRunningChanged: if (running) warmth.seen = 0
                    }
                }
            }
            FieldRow {
                visible: !!root.night.on
                text: qsTr("When")
                Segments {
                    even: true; pad: 10
                    options: [
                        { id: "schedule", label: qsTr("Scheduled") },
                        { id: "always", label: qsTr("Always") }
                    ]
                    current: root.night.mode === "always" ? "always" : "schedule"
                    onPicked: id => root.app.applyChange("screens", "lighting", id === "always" ? { mode: "always" } : { mode: "schedule", from: root.night.from || "20:00", to: root.night.to || "07:00" }, null, qsTr("Night light schedule updated"))
                }
            }
            HoursRow {
                visible: !!root.night.on && root.night.mode !== "always"
                from: root.night.from || "20:00"; to: root.night.to || "07:00"
                onChose: (from, to) => root.app.applyChange("screens", "lighting", { mode: "schedule", from: from, to: to }, null, qsTr("Night light schedule updated"))
            }
        }

        // Row 3 (only if the computer has an NVIDIA GPU or two of them)
        ASection {
            visible: !!(root.disp.gpu && (root.disp.gpu.hasNvidia || root.disp.gpu.two))
            whole: true
            app: root.app; anchorId: "graphics"
            title: qsTr("Graphics card")
            FieldRow {
                visible: !!(root.disp.gpu && root.disp.gpu.two)
                text: qsTr("How to use the two")
                hint: root.disp.gpu && root.disp.gpu.power ? qsTr("The powerful one does everything. It applies the next time you sign in.") : qsTr("The powerful one wakes up for games, and the battery lasts longer. It applies the next time you sign in.")
                Segments {
                    even: true; pad: 10
                    options: [{ id: "save", label: qsTr("When needed") }, { id: "power", label: qsTr("Always the powerful one") }]
                    current: root.disp.gpu && root.disp.gpu.power ? "power" : "save"
                    onPicked: id => root.app.applyChange("system", "graphics", { power: id === "power" }, null, qsTr("It applies the next time you sign in"))
                }
            }
            FieldRow {
                visible: !!(root.disp.gpu && root.disp.gpu.hasNvidia)
                text: root.disp.gpu ? (root.disp.gpu.name || "NVIDIA") : "NVIDIA"
                hint: qsTr("The NVIDIA driver performs better in games; it applies on restart and you can roll back if anything goes wrong.")
                value: root.disp.gpu && root.disp.gpu.nvidiaActive ? qsTr("NVIDIA driver") : qsTr("Open-source driver")
                RoundButton {
                    visible: !!(root.disp.gpu && root.disp.gpu.canSwitch)
                    size: 32; soft: true
                    label: root.disp.gpu && root.disp.gpu.nvidiaActive ? qsTr("Switch to open-source") : qsTr("Use NVIDIA driver")
                    onClicked: {
                        var nextDrv = root.disp.gpu && root.disp.gpu.nvidiaActive ? "free" : "nvidia";
                        root.app.applyChange(
                            "system",
                            "graphics",
                            { driver: nextDrv },
                            null,
                            nextDrv === "nvidia" ? qsTr("Preparing NVIDIA driver") : qsTr("Preparing open-source driver")
                        );
                    }
                }
            }
        }
    }

    // ==================== PAGE 4: SOUND (Pairs) ====================
    Pairs {
        visible: !root.isDisplays
        width: parent.width

        // Fila 1 izquierda: Salidas
        ASection {
            app: root.app; anchorId: "outputs"
            title: qsTr("Audio outputs")
            FieldRow {
                visible: !(root.snd.outputs && root.snd.outputs.length)
                text: qsTr("No audio outputs")
            }
            Repeater {
                model: root.snd.outputs || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.description || modelData.name
                    value: qsTr("%1%").arg(Math.round((Number(modelData.volume) || 0) * 100))
                    RoundButton {
                        size: 30; on: !!modelData.default; icon: modelData.muted ? "mute" : "speaker"
                        tip: modelData.muted ? qsTr("Turn on") : qsTr("Mute")
                        onClicked: root.app.applyChange("sound", "output", { id: modelData.id, muted: !modelData.muted }, null, modelData.muted ? qsTr("Sound unmuted") : qsTr("Sound muted"))
                    }
                    Vessel {
                        width: 120
                        value: Math.max(0, Math.min(1, (Number(modelData.volume) || 0) / (root.snd.overAmplify ? 1.5 : 1.0)))
                        live: false
                        onMoved: v => {
                            var vol = Math.round(v * (root.snd.overAmplify ? 1.5 : 1.0) * 100) / 100;
                            root.app.applyChange("sound", "output", { id: modelData.id, volume: vol }, null, qsTr("Volume set to %1%").arg(Math.round(vol * 100)));
                        }
                    }
                    RoundButton {
                        visible: !modelData.default
                        size: 30; soft: true; label: qsTr("Use")
                        onClicked: root.app.applyChange("sound", "output", { id: modelData.id, default: true }, null, qsTr("Output changed"))
                    }
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Allow volume above 100%")
                hint: qsTr("Useful on laptops with quiet speakers")
                on: !!root.snd.overAmplify
                onToggled: root.app.applyChange("sound", "options", { overAmplify: !root.snd.overAmplify }, null, qsTr("Volume boost updated"))
            }
            FieldRow {
                visible: !!(root.snd.outputs && root.snd.outputs.length)
                text: qsTr("Test speakers")
                RoundButton { size: 30; soft: true; label: qsTr("Left", "short"); onClicked: root.app.be.call("sound", "test_speaker", { channel: "left" }, function() { root.app.toast.show(qsTr("Testing left channel")); }) }
                RoundButton { size: 30; soft: true; label: qsTr("Right", "short"); onClicked: root.app.be.call("sound", "test_speaker", { channel: "right" }, function() { root.app.toast.show(qsTr("Testing right channel")); }) }
                RoundButton { size: 30; soft: true; label: qsTr("Both"); onClicked: root.app.be.call("sound", "test_speaker", { channel: "stereo" }, function() { root.app.toast.show(qsTr("Testing both speakers")); }) }
            }
        }

        // Row 1 right: Microphone and inputs
        ASection {
            app: root.app; anchorId: "inputs"
            title: qsTr("Microphone & inputs")
            FieldRow {
                visible: !(root.snd.inputs && root.snd.inputs.length)
                text: qsTr("No microphones detected")
            }
            Repeater {
                model: root.snd.inputs || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.description || modelData.name
                    value: qsTr("%1%").arg(Math.round((Number(modelData.volume) || 0) * 100))
                    RoundButton {
                        size: 30; on: !!modelData.default; icon: modelData.muted ? "micoff" : "mic"
                        onClicked: root.app.applyChange("sound", "input", { id: modelData.id, muted: !modelData.muted }, null, modelData.muted ? qsTr("Microphone unmuted") : qsTr("Microphone muted"))
                    }
                    Vessel {
                        width: 120
                        value: Math.max(0, Math.min(1, Number(modelData.volume) || 0))
                        live: false
                        onMoved: v => root.app.applyChange("sound", "input", { id: modelData.id, volume: Math.round(v * 100) / 100 }, null, qsTr("Microphone set to %1%").arg(Math.round(v * 100)))
                    }
                }
            }
            FieldRow {
                visible: !!(root.snd.inputs && root.snd.inputs.length)
                text: qsTr("Voice test")
                RoundButton {
                    size: 30; soft: true; icon: "mic"
                    label: root.testingMic ? qsTr("Measuring…") : qsTr("Test")
                    onClicked: {
                        root.testingMic = true;
                        root.app.be.call("sound", "test_micro", {}, function(r) {
                            root.testingMic = false;
                            if (r && r.ok) root.micLevel = Number(r.level) || 0;
                        });
                    }
                }
            }
        }

        // Row 2 (full width only if apps are playing audio)
        ASection {
            visible: !!(root.snd.streams && root.snd.streams.length)
            whole: true
            app: root.app; anchorId: "apps"
            title: qsTr("Volume by app")
            Repeater {
                model: root.snd.streams || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.app || modelData.name || qsTr("App")
                    value: qsTr("%1%").arg(Math.round((Number(modelData.volume) || 0) * 100))
                    AppBadge {
                        iconName: modelData.icon || ""
                        label: modelData.app || modelData.name || ""
                        fallbackIcon: "speaker"
                        size: 26
                    }
                    RoundButton {
                        size: 30; icon: modelData.muted ? "mute" : "speaker"
                        onClicked: root.app.applyChange("sound", "app", { id: modelData.id, muted: !modelData.muted }, null, qsTr("Mute updated"))
                    }
                    Vessel {
                        width: 140
                        value: Math.max(0, Math.min(1, Number(modelData.volume) || 0))
                        live: false
                        onMoved: v => root.app.applyChange("sound", "app", { id: modelData.id, volume: Math.round(v * 100) / 100 }, null, qsTr("Volume updated"))
                    }
                }
            }
        }
    }
}
