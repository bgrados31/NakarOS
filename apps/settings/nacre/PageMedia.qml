import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Arrange.js" as Arrange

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
    property string readOutputs: ""         // as the computer has them: only a real change replaces what is being arranged
    readonly property bool dirtyDisplays: draftOutputs.length > 0 && JSON.stringify(draftOutputs) !== readOutputs

    // ── sound ──
    readonly property var sinks: snd.outputs || []
    readonly property var mics: snd.inputs || []
    readonly property var playing: snd.streams || []
    readonly property var sink: sinks.find(o => o.default) ?? ({})
    readonly property var mic: mics.find(o => o.default) ?? ({})
    property real micLevel: 0
    property real heard: 0                  // the loudest of the last while
    property bool testingMic: false
    function change(action, what, said) { app.applyChange("sound", action, what, null, said) }
    function tryOut(channel, said) { app.be.call("sound", "test_speaker", { channel: channel }, r => app.toast.show(r.ok ? said : r.error, !r.ok)) }
    function modeName(id) { return id === "calls" ? qsTr("Calls (with microphone)") : qsTr("Music (best sound)") }
    function brief(text, most) { return text.length > most ? text.slice(0, most - 1).trim() + "…" : text }

    // While the page is open, what changes outside shows up by itself; the microphone is only heard during its test
    readonly property bool followed: !!app && app.pageId === "sound"
    property int followJob: 0
    property int micJob: 0
    onFollowedChanged: {
        if (followJob) app.be.talk.cancel(followJob);
        followJob = followed ? app.be.talk.ask("sound.follow", {}, null, line => { if (line.chunk) app.be.setArea("sound", line.chunk); }) : 0;
        if (!followed) testingMic = false;
    }
    onTestingMicChanged: {
        if (micJob) app.be.talk.cancel(micJob);
        micJob = 0; micLevel = 0; heard = 0;
        if (testingMic) micJob = app.be.talk.ask("sound.listen", {}, r => { micJob = 0; testingMic = false; if (!r.ok && r.error) app.toast.show(r.error, true); },
            line => { if (line.chunk === undefined) return; micLevel = Number(line.chunk) || 0; heard = Math.max(micLevel, heard - 3); });
    }
    Component.onDestruction: { if (followJob) app?.be?.talk.cancel(followJob); if (micJob) app?.be?.talk.cancel(micJob); }

    // A speaker or a microphone: silence it, its volume, and use it
    component Device: FieldRow {
        id: device
        required property int index
        property var it: ({})
        property string action
        property string sign
        property real most: 1
        property bool several: false
        text: it.description || it.name || ""
        value: qsTr("%1%").arg(Math.round((tube.dragging ? tube.held * most : Number(it.volume) || 0) * 100))
        RoundButton {
            size: 30; on: !!device.it.default; icon: device.sign
            tip: device.it.muted ? qsTr("Turn on") : qsTr("Mute")
            onClicked: root.change(device.action, { id: device.it.id, muted: !device.it.muted }, "")
        }
        Vessel {
            id: tube
            anchors.verticalCenter: parent.verticalCenter
            width: 120; live: false
            value: Math.max(0, Math.min(1, (Number(device.it.volume) || 0) / device.most))
            onMoved: v => root.change(device.action, { id: device.it.id, volume: Math.round(v * device.most * 100) / 100 }, "")
        }
        // The one in use keeps the space of the button, so that every slider stays in the same column
        Item {
            visible: device.several
            width: use.width; height: 30
            RoundButton {
                id: use
                visible: !device.it.default
                size: 30; soft: true; label: qsTr("Use")
                onClicked: root.change(device.action, { id: device.it.id, default: true }, device.action === "input" ? qsTr("Microphone changed") : qsTr("Output changed"))
            }
            VIcon { visible: !!device.it.default; anchors.centerIn: parent; name: "check"; size: 18; color: Theme.accentText }
        }
    }
    // Speakers or headphones, when both are sockets of the same device
    component PortRow: PickRow {
        id: port
        property var it: ({})
        property string action
        readonly property var all: it.ports || []
        visible: all.length > 1
        text: qsTr("Connector")
        value: all.find(p => p.id === it.port)?.name ?? ""
        onOpened: from => root.app.openPick(from, all.map(p => ({ label: p.name, on: p.id === it.port, fn: () => root.change(port.action, { port: p.id }, p.name) })))
    }

    onOutputsChanged: {
        const now = JSON.stringify(outputs || []);
        if (now === readOutputs) return;
        readOutputs = now;
        draftOutputs = JSON.parse(now);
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
        draftOutputs = Arrange.resized(draftOutputs, arr, selectedOut);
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
        const m = o.modes.length ? Arrange.mode(o) : null;
        return m ? qsTr("%1×%2 · %3 Hz").arg(m.w).arg(m.h).arg(Math.round(m.hz)) : qsTr("Automatic", "display");
    }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.isDisplays ? qsTr("Displays") : qsTr("Sound")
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
                    size: 28; label: qsTr("Discard")
                    onClicked: root.draftOutputs = JSON.parse(root.readOutputs)
                },
                RoundButton {
                    visible: root.dirtyDisplays
                    size: 28; filled: true; icon: "check"; label: qsTr("Apply changes")
                    onClicked: if (root.dirtyDisplays) root.app.applyDisplays(root.draftOutputs)
                }
            ]
            FieldRow {
                below: MonitorCanvas {
                    width: parent.width
                    height: root.low ? 176 : root.draftOutputs.length > 1 ? 260 : 196
                    outputs: root.draftOutputs
                    selected: root.selectedOut
                    onPicked: name => root.selectedOut = name
                    onMoved: (name, nx, ny, pull) => root.draftOutputs = Arrange.moved(JSON.parse(JSON.stringify(root.draftOutputs)), name, nx, ny, pull)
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
                text: qsTr("Resolution & refresh rate")
                value: root.modeLabel(root.selObj)
                onOpened: from => {
                    if (!root.selObj || !root.selObj.modes) return;
                    var said = m => qsTr("%1×%2 · %3 Hz").arg(m.w).arg(m.h).arg(Math.round(m.hz)), now = root.modeLabel(root.selObj);
                    // The largest first, and each one once: some differ only in what nobody sees
                    var items = root.selObj.modes.slice().sort((a, b) => b.w * b.h - a.w * a.h || b.hz - a.hz)
                        .filter((m, i, all) => said(m) === now ? m.id === root.selObj.currentModeId : all.findIndex(o => said(o) === said(m)) === i).map(function(m) {
                        var lbl = said(m);
                        return {
                            label: m.preferred ? qsTr("%1 (recommended)").arg(lbl) : lbl,
                            on: m.id === root.selObj.currentModeId,
                            fn: function() { root.patchSelected(function(o) { o.currentModeId = m.id; }); }
                        };
                    });
                    root.app.openPick(from, items);
                }
            }
            PickRow {
                readonly property int now: root.selObj ? Math.round((Number(root.selObj.scale) || 1) * 100) : 100
                width: parent.width
                text: qsTr("Scale")
                value: qsTr("%1%").arg(now)
                onOpened: from => root.app.openPick(from, [100, 125, 150, 175, 200, 225, 250, 300].concat(now).filter((s, i, all) => all.indexOf(s) === i).sort((a, b) => a - b)
                    .map(s => ({ label: qsTr("%1%").arg(s), on: s === now, fn: () => root.patchSelected(o => { o.scale = s / 100; }) })))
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
                        root.app.applyChange("screens", "lighting", { temperature: k }, null, qsTr("Night light: %1 K").arg(k), () => root.app.be.call("screens", "lighting_preview", {}));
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

        // Row 1 left: outputs
        ASection {
            app: root.app; anchorId: "outputs"
            title: qsTr("Audio outputs")
            FieldRow {
                visible: !root.sinks.length
                text: qsTr("No audio outputs")
            }
            Repeater {
                model: root.sinks.length      // by position: a new list must not take away what is being dragged
                delegate: Device {
                    it: root.sinks[index] ?? ({})
                    action: "output"
                    several: root.sinks.length + (root.snd.elsewhere || []).length > 1
                    most: root.snd.overAmplify ? 1.5 : 1
                    sign: it.muted ? "mute" : it.kind === "headphones" || it.kind === "bluetooth" ? "headset" : it.kind === "screen" ? "desktop" : "speaker"
                }
            }
            // Plugged in, but its card is busy with another one
            Repeater {
                model: root.snd.elsewhere || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.description
                    RoundButton { size: 30; soft: true; label: qsTr("Use"); onClicked: root.change("output", { card: modelData.card, profile: modelData.profile, port: modelData.port }, qsTr("Output changed")) }
                }
            }
            PortRow { it: root.sink; action: "output" }
            PickRow {
                visible: (root.sink.modes || []).length > 1
                text: qsTr("Headset mode")
                value: root.modeName(root.sink.mode)
                onOpened: from => root.app.openPick(from, root.sink.modes.map(m => ({ label: root.modeName(m.id), on: m.id === root.sink.mode, fn: () => root.change("output", { mode: m.id }, root.modeName(m.id)) })))
            }
            FieldRow {
                visible: !!root.sink.balances
                readonly property real at: balance.dragging ? balance.held : Number(root.sink.balance) || 0
                text: qsTr("Balance")
                value: Math.abs(at) < .02 ? qsTr("Centered", "balance") : at < 0 ? qsTr("Left %1%").arg(Math.round(-at * 100)) : qsTr("Right %1%").arg(Math.round(at * 100))
                Vessel {
                    id: balance
                    anchors.verticalCenter: parent.verticalCenter
                    width: 120; center: true; live: false
                    value: Number(root.sink.balance) || 0
                    onMoved: v => root.change("output", { balance: Math.round(v * 100) / 100 }, "")
                    onReset: root.change("output", { balance: 0 }, "")
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Allow volume above 100%")
                hint: qsTr("Useful on laptops with quiet speakers")
                on: !!root.snd.overAmplify
                onToggled: root.change("options", { overAmplify: !root.snd.overAmplify }, qsTr("Volume boost updated"))
            }
            FieldRow {
                visible: root.sinks.length > 0
                text: qsTr("Test speakers")
                RoundButton { size: 30; soft: true; label: qsTr("Left", "short"); onClicked: root.tryOut("left", qsTr("Testing left channel")) }
                RoundButton { size: 30; soft: true; label: qsTr("Right", "short"); onClicked: root.tryOut("right", qsTr("Testing right channel")) }
                RoundButton { size: 30; soft: true; label: qsTr("Both"); onClicked: root.tryOut("both", qsTr("Testing both speakers")) }
            }
        }

        // Row 1 right: microphones
        ASection {
            app: root.app; anchorId: "inputs"
            title: qsTr("Microphone & inputs")
            FieldRow {
                visible: !root.mics.length
                text: qsTr("No microphones detected")
            }
            Repeater {
                model: root.mics.length
                delegate: Device {
                    it: root.mics[index] ?? ({})
                    action: "input"
                    several: root.mics.length > 1
                    sign: it.muted ? "micoff" : "mic"
                }
            }
            PortRow { it: root.mic; action: "input" }
            FieldRow {
                visible: root.mics.length > 0
                text: qsTr("Voice test")
                hint: !root.testingMic ? qsTr("Nothing is recorded: you only see how loud you are") : root.mic.muted ? qsTr("The microphone is muted") : root.micLevel > 88 ? qsTr("Too loud: lower it a little") : root.heard > 35 ? qsTr("You can be heard") : qsTr("Say something")
                RoundButton {
                    size: 30; soft: !root.testingMic; filled: root.testingMic
                    label: root.testingMic ? qsTr("Stop") : qsTr("Test")
                    onClicked: root.testingMic = !root.testingMic
                }
                below: Rectangle {
                    visible: root.testingMic
                    width: parent.width; height: visible ? 8 : 0; radius: Theme.r(4)
                    color: Theme.creamA(.14)
                    Rectangle {
                        height: parent.height; radius: Theme.r(4)
                        width: Math.max(root.micLevel > 0 ? height : 0, parent.width * root.micLevel / 100)
                        color: root.micLevel > 88 ? Theme.danger : Theme.teal
                        Behavior on width { NumberAnimation { duration: 90 } }
                    }
                }
            }
            Repeater {
                model: root.snd.listening || []
                delegate: FieldRow {
                    required property var modelData
                    text: modelData.name
                    hint: qsTr("Listening to the microphone now")
                    AppBadge { anchors.verticalCenter: parent.verticalCenter; iconName: modelData.icon || ""; label: modelData.name; fallbackIcon: "mic"; size: 26 }
                }
            }
        }

        // Row 2: the mixer. Each app with its own volume and its own device
        ASection {
            whole: true
            app: root.app; anchorId: "apps"
            title: qsTr("Volume by app")
            FieldRow {
                visible: !root.playing.length
                text: qsTr("Nothing is playing")
                hint: qsTr("Each app shows up here when it makes a sound, with its own volume and device")
            }
            Repeater {
                model: root.playing.length
                delegate: FieldRow {
                    id: one
                    required property int index
                    readonly property var it: root.playing[index] ?? ({})
                    text: it.app || it.name || qsTr("App")
                    hint: it.app ? it.name || "" : it.media && it.media !== it.name ? it.media : ""
                    value: qsTr("%1%").arg(Math.round((bar.dragging ? bar.held : Number(it.volume) || 0) * 100))
                    AppBadge {
                        anchors.verticalCenter: parent.verticalCenter
                        iconName: one.it.icon || ""; label: one.text; fallbackIcon: ""; size: 26
                    }
                    RoundButton {
                        size: 30; icon: one.it.muted ? "mute" : "speaker"; on: !!one.it.muted
                        tip: one.it.muted ? qsTr("Turn on") : qsTr("Mute")
                        onClicked: root.change("app", { id: one.it.id, muted: !one.it.muted }, "")
                    }
                    Vessel {
                        id: bar
                        anchors.verticalCenter: parent.verticalCenter
                        width: root.slim ? 100 : 200
                        value: Math.max(0, Math.min(1, Number(one.it.volume) || 0))
                        live: false
                        onMoved: v => root.change("app", { id: one.it.id, volume: Math.round(v * 100) / 100 }, "")
                    }
                    RoundButton {
                        id: where
                        visible: root.sinks.length > 1
                        size: 30; soft: true; tip: qsTr("Where it plays")
                        width: root.slim ? 130 : 210
                        readonly property var on_: root.sinks.find(o => o.id === one.it.output)
                        label: root.brief(on_?.description ?? qsTr("Choose"), root.slim ? 14 : 24)
                        onClicked: root.app.openPick(where, root.sinks.map(o => ({ label: o.description || o.name, on: o.id === one.it.output, fn: () => root.change("app", { id: one.it.id, output: o.id }, qsTr("%1 now plays on %2").arg(one.text).arg(o.description || o.name)) })))
                    }
                }
            }
        }
    }
}
