import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako
import ".."

// Settings › Mascot: stage with live Nako and its settings in aligned rows.
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property var m: app && app.be && app.be.mascot ? app.be.mascot : ({})
    readonly property string defaultName: "Nako" // untranslated
    readonly property string mascotName: m.name || defaultName
    readonly property bool on: m.enabled !== false
    readonly property string look: m.look === "soft" || m.look === "pixel" ? m.look : "theme"
    readonly property string size: m.size === "small" || m.size === "big" ? m.size : "middle"
    readonly property string tint: m.color || "theme"
    readonly property string talk: m.talk || "normal"
    readonly property string outings: m.outings || "clear"
    readonly property var notify: m.notify || ({})
    readonly property var breaks: m.breaks || ({ on: false, minutes: 50 })
    readonly property var stints: Object.assign({ minutes: 25, rest: 5 }, m.focus)
    property var memories: []
    property string goingId: ""          // the memory about to be deleted
    readonly property string birthday: String(m.birthday || "")
    readonly property var voice: m.voice || ({})
    readonly property string voiceTalk: voice.talk === "voice" || voice.talk === "always" ? voice.talk : "never"
    readonly property var chirp: Object.assign({ on: true, style: "drop", pitch: 1, volume: 0.6 }, m.chirp)
    property bool sounding: false
    readonly property bool voiceWake: voice.wake === true
    readonly property string voiceId: String(voice.id || "")
    readonly property real voicePitch: typeof voice.pitch === "number" ? voice.pitch : 1.25
    readonly property real voiceSpeed: typeof voice.speed === "number" ? voice.speed : 1.0
    readonly property string voiceMic: String(voice.mic || "")
    readonly property var service: voice.service || ({})
    readonly property string serviceKind: service.kind === "openai" || service.kind === "elevenlabs" ? service.kind : ""
    readonly property var agent: m.agent || ({})
    readonly property string agentKind: agent.kind === "claude" || agent.kind === "codex" || agent.kind === "other" ? agent.kind : ""
    readonly property string agentCommand: String(agent.command || "")
    readonly property bool agentAsk: agent.ask !== false
    readonly property var micList: app && app.be && app.be.sound && app.be.sound.inputs ? app.be.sound.inputs : []

    // Live state from `nakar voice state` and `nakar agent state`
    property var voiceState: null
    property var agentState: null
    readonly property var agentList: agentState && agentState.agents ? agentState.agents : []
    readonly property var ghInfo: agentState && agentState.github ? agentState.github : ({ has: false, session: false })
    readonly property bool ghReady: ghInfo.has === true && ghInfo.session === true
    readonly property bool engineOk: !voiceState || voiceState.engine !== false
    readonly property var earInfo: voiceState && voiceState.ear ? voiceState.ear : ({ ready: false, bytes: 0 })
    readonly property bool earReady: engineOk && earInfo.ready === true
    readonly property var voiceList: voiceState && voiceState.voices ? voiceState.voices : []
    readonly property bool hasLocalVoice: voiceList.some(v => v.ready === true)
    readonly property bool hasApiKey: !!(voiceState && voiceState.key === true)
    property string downloadingId: ""
    property int downloadPct: 0
    property bool serviceOpen: false
    onServiceKindChanged: if (serviceKind !== "") serviceOpen = true

    readonly property int bdayMonth: birthday.length === 5 ? parseInt(birthday.slice(0, 2), 10) : 0
    readonly property int bdayDay: birthday.length === 5 ? parseInt(birthday.slice(3, 5), 10) : 0
    property int clickTurn: 0

    readonly property var tints: [
        { id: "theme", label: qsTr("From theme") },
        { id: "coral", label: qsTr("Coral") },
        { id: "pearl", label: qsTr("Pearl") },
        { id: "mint", label: qsTr("Mint") },
        { id: "lilac", label: qsTr("Lilac") },
        { id: "honey", label: qsTr("Honey") }
    ]

    readonly property var examples: [
        qsTr("remind me in 10 minutes to call mom"),
        qsTr("volume to 40"),
        qsTr("dance"),
        qsTr("how much battery is left")
    ]

    function themeLook() {
        var l = Theme.data && Theme.data.mascot ? Theme.data.mascot.look : "";
        return l === "pixel" ? "pixel" : "soft";
    }
    function lookFor(id) {
        return !id || id === "theme" ? themeLook() : id;
    }
    function toneFor(id) {
        var own = Theme.data && Theme.data.mascot ? Theme.data.mascot.color : "";
        return Colors.tone(!id || id === "theme" ? own : id, Theme.red);
    }
    function maxDay(mo) {
        if (mo === 2) return 29;
        if (mo === 4 || mo === 6 || mo === 9 || mo === 11) return 30;
        return 31;
    }
    function two(n) { return (n < 10 ? "0" : "") + n; }
    function monthNames() {
        return [
            qsTr("January"), qsTr("February"), qsTr("March"), qsTr("April"),
            qsTr("May", "month"), qsTr("June"), qsTr("July"), qsTr("August"),
            qsTr("September"), qsTr("October"), qsTr("November"), qsTr("December")
        ];
    }
    function birthdayLabel() {
        if (bdayMonth < 1 || bdayMonth > 12 || bdayDay < 1) return qsTr("Not set");
        return qsTr("%1 of %2").arg(bdayDay).arg(monthNames()[bdayMonth - 1]);
    }

    // `now`: it is not a choice of the person but what follows from something already done (a voice that has just been downloaded)
    function put(payload, msg, react, now) {
        if (!app) return;
        (now ? app.applyNow : app.applyChange)("mascot", "apply", payload, null, msg || qsTr("Mascot updated"));
        if (react) react();
    }
    function putNotify(key, val) {
        var n = {}; n[key] = val;
        put({ notify: n }, qsTr("Nako notifications updated"));
    }
    function putVoice(patch, msg, react) {
        put({ voice: patch }, msg || qsTr("Voice updated"), react);
    }
    function putService(patch, msg) {
        put({ voice: { service: patch } }, msg || qsTr("Voice service updated"));
    }
    function putAgent(patch, msg) {
        put({ agent: patch }, msg || qsTr("Agent updated"));
    }
    // How it sounds when speaking: plays immediately when changed
    function putChirp(patch) {
        put({ chirp: patch }, qsTr("Nako's sound updated"));
        if (patch.on !== false) hearChirp(patch);
    }
    function hearChirp(patch) {
        var c = Object.assign({}, chirp, patch || {});
        chirper.pitch = c.pitch; chirper.volume = c.volume;
        chirper.say(qsTr("Hi! I'm %1. How do I sound?").arg(root.mascotName), c.style);
        sounding = true; quietly.restart();
        if (root.on) { nako.play("nod"); nako.talking = true; }
    }
    function agentReady(id) {
        if (id === "" || id === "other") return true;
        for (var i = 0; i < agentList.length; i++) {
            if (agentList[i].id === id) return agentList[i].ready === true;
        }
        return false;
    }
    function reloadAgent() {
        if (!app) return;
        agentStatusProc.running = false;
        agentStatusProc.command = app.nakar("agent", "state");
        agentStatusProc.running = true;
    }
    // What it remembers: `nakar memories`
    function reloadMemories() {
        if (!app || memoryProc.running) return;
        memoryProc.command = app.nakar("memories", "list");
        memoryProc.running = true;
    }
    function forget(id) {
        if (!app || forgetProc.running) return;
        goingId = "";
        forgetProc.command = app.nakar("memories", "remove", id);
        forgetProc.running = true;
    }
    function reloadVoice() {
        if (!app) return;
        voiceStatusProc.running = false;
        voiceStatusProc.command = app.nakar("voice", "state");
        voiceStatusProc.running = true;
    }
    function downloadVoice(id) {
        if (!app || downloadingId !== "") return;
        downloadingId = id;
        downloadPct = 0;
        voiceDownloadProc.targetId = id;
        voiceDownloadProc.command = app.nakar("voice", "download", id);
        voiceDownloadProc.running = true;
    }
    function removeVoice(id) {
        if (!app || downloadingId !== "") return;
        voiceRemoveProc.targetId = id;
        voiceRemoveProc.command = app.nakar("voice", "remove", id);
        voiceRemoveProc.running = true;
    }
    function chooseOwnVoice() {
        if (!app) return;
        app.chooser.open(qsTr("Choose Piper voice (.onnx)"), function(paths) {
            if (!paths || !paths.length) return;
            voiceAddProc.command = app.nakar("voice", "add", paths[0]);
            voiceAddProc.running = true;
        });
    }
    function speakSample(specificId) {
        if (!app) return;
        var vid = specificId !== undefined ? specificId : voiceId;
        var payload = {
            say: qsTr("Hi! I’m %1").arg(root.mascotName),
            voice: vid,
            tone: root.voicePitch,
            speed: root.voiceSpeed
        };
        if (specificId === undefined && root.serviceKind !== "") {
            payload.service = {
                kind: root.serviceKind,
                url: root.service.url || "",
                voice: root.service.voice || "",
                model: root.service.model || ""
            };
        }
        voiceSpeakProc.running = false;
        voiceSpeakProc.command = app.nakar("voice", "say", JSON.stringify(payload));
        voiceSpeakProc.running = true;
        if (root.on) {
            nako.play("greet");
            nako.sign("note");
        }
    }
    function saveApiKey(raw) {
        if (!app) return;
        voiceKeyProc.pendingKey = String(raw || "");
        voiceKeyProc.running = false;
        voiceKeyProc.command = app.nakar("voice", "key");
        voiceKeyProc.stdinEnabled = true;
        voiceKeyProc.running = true;
    }
    function currentMicLabel() {
        if (!voiceMic) return qsTr("System default");
        for (var i = 0; i < micList.length; i++) {
            if (micList[i].name === voiceMic) return micList[i].description || micList[i].name;
        }
        return voiceMic;
    }
    function openMicPick(from) {
        var items = [{
            label: qsTr("System default"),
            on: root.voiceMic === "",
            fn: function() { root.putVoice({ mic: "" }, qsTr("Microphone updated")); }
        }];
        for (var i = 0; i < micList.length; i++) {
            (function(inp) {
                items.push({
                    label: inp.description || inp.name,
                    on: root.voiceMic === inp.name,
                    fn: function() { root.putVoice({ mic: inp.name }, qsTr("Microphone updated")); }
                });
            })(micList[i]);
        }
        app.openPick(from, items, true);
    }

    Component.onCompleted: Qt.callLater(() => {
        if (root.app && root.app.be) root.app.be.loadArea("sound", false);
        root.reloadVoice();
        root.reloadAgent();
        root.reloadMemories();
    })
    function askNako(phrase) {
        if (!app) return;
        Quickshell.execDetached(app.nakar("nako", phrase));
        if (root.on) {
            nako.play(phrase.indexOf("bail") >= 0 ? "dance" : "nod");
            nako.sign("note");
        }
        app.toast.show(qsTr("Asked %1: %2").arg(root.mascotName).arg(phrase), false);
    }

    function openMonthPick(from) {
        var names = monthNames();
        var items = [];
        for (var i = 0; i < names.length; i++) {
            (function(mo) {
                items.push({
                    label: names[mo - 1],
                    on: root.bdayMonth === mo,
                    fn: function() {
                        var d = root.bdayDay >= 1 ? Math.min(root.bdayDay, root.maxDay(mo)) : 1;
                        root.put({ birthday: root.two(mo) + "-" + root.two(d) }, qsTr("Birthday saved"), function() {
                            if (root.on) { nako.play("celebrate"); nako.sign("heart"); }
                        });
                    }
                });
            })(i + 1);
        }
        app.openPick(from, items, true);
    }
    function openDayPick(from) {
        var mo = root.bdayMonth >= 1 ? root.bdayMonth : 1;
        var limit = root.maxDay(mo);
        var items = [];
        for (var d = 1; d <= limit; d++) {
            (function(day) {
                items.push({
                    label: String(day),
                    on: root.bdayDay === day,
                    fn: function() {
                        root.put({ birthday: root.two(mo) + "-" + root.two(day) }, qsTr("Birthday saved"), function() {
                            if (root.on) { nako.play("celebrate"); nako.sign("heart"); }
                        });
                    }
                });
            })(d);
        }
        app.openPick(from, items, true);
    }

    Copier { id: copier }
    Speech { id: chirper; bin: root.app ? root.app.nakar("voice")[0] : "nakar" } // untranslated
    Timer { id: quietly; interval: 1700; onTriggered: { root.sounding = false; nako.talking = false; } }

    Process {
        id: voiceStatusProc
        stdout: StdioCollector {
            onStreamFinished: {
                try { root.voiceState = JSON.parse(text); } catch (e) {}
            }
        }
    }
    Process {
        id: memoryProc
        stdout: StdioCollector {
            onStreamFinished: {
                try { root.memories = JSON.parse(text).memories || []; } catch (e) { root.memories = []; }
            }
        }
    }
    Process {
        id: forgetProc
        onExited: code => {
            root.reloadMemories();
            if (root.app) root.app.toast.show(code === 0 ? qsTr("Forgotten") : qsTr("Couldn't remove"), code !== 0);
        }
    }
    Timer { id: calm; interval: 3500; onTriggered: root.goingId = "" }
    Process {
        id: agentStatusProc
        stdout: StdioCollector {
            onStreamFinished: {
                try { root.agentState = JSON.parse(text); } catch (e) {}
            }
        }
    }
    Process {
        id: voiceDownloadProc
        property string targetId: ""
        stdout: SplitParser {
            onRead: line => {
                try {
                    var o = JSON.parse(line);
                    if (o.total > 0) root.downloadPct = Math.max(0, Math.min(100, Math.round(o.sofar * 100 / o.total)));
                    else if (o.ready) root.downloadPct = 100;
                } catch (e) {}
            }
        }
        stderr: StdioCollector { id: dlErr }
        onExited: code => {
            var id = targetId;
            root.downloadingId = "";
            root.downloadPct = 0;
            root.reloadVoice();
            if (code === 0) {
                if (id !== "ear" && root.voiceId === "") root.put({ voice: { id: id } }, qsTr("Voice downloaded"), null, true);
                else if (root.app) root.app.toast.show(id === "ear" ? qsTr("Speech recognition downloaded") : qsTr("Voice downloaded"), false);
            } else if (root.app) {
                root.app.toast.show(dlErr.text.trim() || qsTr("Download failed"), true);
            }
        }
    }
    Process {
        id: voiceRemoveProc
        property string targetId: ""
        stderr: StdioCollector { id: rmErr }
        onExited: code => {
            var id = targetId;
            root.reloadVoice();
            if (code === 0) {
                if (id === root.voiceId) root.put({ voice: { id: "" } }, qsTr("Voice removed"), null, true);
                else if (root.app) root.app.toast.show(id === "ear" ? qsTr("Speech recognition removed") : qsTr("Voice removed"), false);
            } else if (root.app) {
                root.app.toast.show(rmErr.text.trim() || qsTr("Couldn't remove"), true);
            }
        }
    }
    Process {
        id: voiceAddProc
        stdout: StdioCollector { id: addOut }
        stderr: StdioCollector { id: addErr }
        onExited: code => {
            root.reloadVoice();
            if (code === 0) {
                var newId = addOut.text.trim();
                if (newId) root.put({ voice: { id: newId } }, qsTr("Voice added"), null, true);
                else if (root.app) root.app.toast.show(qsTr("Voice added"), false);
            } else if (root.app) {
                root.app.toast.show(addErr.text.trim() || qsTr("Could not add voice"), true);
            }
        }
    }
    Process { id: voiceSpeakProc }
    Process {
        id: voiceKeyProc
        property string pendingKey: ""
        stdinEnabled: true
        onStarted: {
            write(pendingKey);
            stdinEnabled = false;
        }
        onExited: code => {
            stdinEnabled = true;
            var cleared = pendingKey === "";
            pendingKey = "";
            root.reloadVoice();
            if (root.app) {
                if (code === 0) root.app.toast.show(cleared ? qsTr("API key deleted") : qsTr("API key saved"), false);
                else root.app.toast.show(qsTr("Could not save API key"), true);
            }
        }
    }

    // ==================== Cabecera ====================
    PageHeader {
        app: root.app
        slim: root.slim
        title: qsTr("Mascot")
        subtitle: qsTr("Nako on your desktop: look, color, alerts, and breaks.")
        resettable: true
        modifiedCount: root.app ? root.app.be.modifiedList("mascot").length : 0
    }

    // ==================== Stage with live Nako ====================
    Slab {
        id: stage
        radius: Theme.r(26)
        width: parent.width
        height: root.slim ? 248 : 206

        // Suelo suave bajo Nako
        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: Math.round(parent.height * 0.34)
            radius: stage.radius
            color: Theme.fade(Theme.red, Theme.dark ? 0.08 : 0.06)
        }

        // Gaze tracking across the whole stage
        MouseArea {
            id: stageMouse
            anchors.fill: parent
            hoverEnabled: true
            acceptedButtons: Qt.NoButton
            onPositionChanged: e => {
                var cx = nakoHost.x + nakoHost.width / 2;
                var cy = nakoHost.y + nakoHost.height * 0.45;
                var gx = Math.max(-1, Math.min(1, (e.x - cx) / 180));
                var gy = Math.max(-1, Math.min(1, (e.y - cy) / 130));
                nako.gaze = Qt.point(gx, gy);
            }
            onExited: nako.gaze = Qt.point(0, 0)
        }

        Item {
            id: nakoHost
            x: root.slim ? Math.round((parent.width - width) / 2) : 28
            y: root.slim ? 12 : Math.round((parent.height - height) / 2)
            width: nako.width
            height: nako.height

            Nako {
                id: nako
                anchors.centerIn: parent
                size: {
                    var base = root.size === "small" ? 88 : root.size === "big" ? 122 : 104;
                    return root.slim ? Math.min(base, 100) : base;
                }
                look: root.lookFor(root.look)
                tone: root.toneFor(root.tint)
                shine: Colors.shine(tone)
                shadow: !Theme.dark
                live: root.visible && Window.active
                still: Theme.plain
                mood: root.on ? "normal" : "asleep"
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    if (!root.on) return;
                    var list = ["greet", "skip", "dance", "laugh", "celebrate", "claw"];
                    var g = list[root.clickTurn % list.length];
                    root.clickTurn++;
                    nako.play(g);
                    nako.sign("heart");
                }
            }
        }

        // Details and toggle next to Nako (or below in a narrow window)
        Column {
            id: stageInfo
            x: root.slim ? 18 : nakoHost.x + nakoHost.width + 24
            y: root.slim ? nakoHost.y + nakoHost.height + 10 : Math.round((parent.height - height) / 2)
            width: root.slim ? parent.width - 36 : Math.max(140, parent.width - x - 24)
            spacing: 8

            Row {
                width: parent.width
                spacing: 12
                Column {
                    width: Math.max(80, parent.width - toggleBtn.width - 12)
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2
                    Say {
                        width: parent.width; title: true; size: root.slim ? 18 : 22
                        text: root.mascotName
                    }
                    Say {
                        width: parent.width; quiet: true; size: 13
                        text: root.on ? qsTr("Keeps you company on your desktop. Tap to say hello.") : qsTr("Fast asleep. Turn Nako on whenever you like.")
                    }
                }
                RoundButton {
                    id: toggleBtn
                    anchors.verticalCenter: parent.verticalCenter
                    size: 36
                    filled: root.on
                    soft: !root.on
                    icon: root.on ? "eye" : "sleep"
                    label: root.on ? qsTr("Active") : qsTr("Off")
                    onClicked: {
                        var next = !root.on;
                        root.put({ enabled: next }, next ? qsTr("Nako is back on your desktop") : qsTr("Nako tucked into the shell"), function() {
                            if (next) nako.play("greet");
                        });
                    }
                }
            }
        }
    }

    // ==================== Sections in rows (Pairs) ====================
    Pairs {
        width: parent.width

        // Fila 1A: Aspecto
        ASection {
            app: root.app; anchorId: "look"
            title: qsTr("Look & feel")

            // Match theme / Soft / Pixel thumbnails drawn with still Nako
            FieldRow {
                text: qsTr("Style")
                below: Row {
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: [
                            { id: "theme", label: qsTr("Match theme") },
                            { id: "soft", label: qsTr("Soft") },
                            { id: "pixel", label: qsTr("Pixel") }
                        ]
                        Rectangle {
                            id: lookCard
                            required property var modelData
                            readonly property bool chosen: root.look === modelData.id
                            width: Math.floor((parent.width - 16) / 3)
                            height: 112
                            radius: Theme.r(16)
                            color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.13) : Theme.creamA(lookMa.containsMouse ? 0.08 : 0.04)
                            border { width: chosen ? 2 : 1; color: chosen ? Theme.red : Theme.lineA(0.14) }
                            clip: true

                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 8
                                spacing: 4
                                Nako {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    size: 54
                                    look: root.lookFor(lookCard.modelData.id)
                                    tone: root.toneFor(root.tint)
                                    shine: Colors.shine(tone)
                                    shadow: false
                                    still: true
                                    live: false
                                }
                                Say {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    size: 12
                                    strong: lookCard.chosen ? 700 : 580
                                    color: lookCard.chosen ? Theme.accentText : Theme.cream
                                    text: lookCard.modelData.label
                                }
                            }
                            MouseArea {
                                id: lookMa
                                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (root.look === lookCard.modelData.id) return;
                                    root.put({ look: lookCard.modelData.id }, qsTr("Style changed"), function() {
                                        if (root.on) nako.play("nod");
                                    });
                                }
                            }
                        }
                    }
                }
            }

            // Size
            FieldRow {
                text: qsTr("Size")
                Segments {
                    even: true
                    options: [
                        { id: "small", label: qsTr("Small") },
                        { id: "middle", label: qsTr("Medium") },
                        { id: "big", label: qsTr("Large") }
                    ]
                    current: root.size
                    onPicked: id => {
                        if (id === root.size) return;
                        root.put({ size: id }, qsTr("Size updated"), function() {
                            if (root.on) nako.play("nod");
                        });
                    }
                }
            }

            // Color: the same little crab on each one ("From theme" first)
            FieldRow {
                text: qsTr("Color")
                below: Grid {
                    width: parent.width
                    columns: width >= 340 ? 3 : 2
                    columnSpacing: 8
                    rowSpacing: 8
                    readonly property real cellW: Math.floor((width - columnSpacing * (columns - 1)) / columns)

                    Repeater {
                        model: root.tints
                        Rectangle {
                            id: shCard
                            required property var modelData
                            readonly property bool chosen: root.tint === modelData.id
                            width: parent.cellW
                            height: 84
                            radius: Theme.r(14)
                            color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.13) : Theme.creamA(shMa.containsMouse ? 0.08 : 0.04)
                            border { width: chosen ? 2 : 1; color: chosen ? Theme.red : Theme.lineA(0.14) }

                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 12
                                spacing: 4
                                Item {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: 44; height: 44
                                    Nako {
                                        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 3 }
                                        size: 38; still: true; live: false; shadow: false
                                        look: root.lookFor(root.look)
                                        tone: root.toneFor(shCard.modelData.id); shine: Colors.shine(tone)
                                    }
                                }
                                Say {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    size: 11.5
                                    strong: shCard.chosen ? 700 : 550
                                    color: shCard.chosen ? Theme.accentText : Theme.cream
                                    text: shCard.modelData.label
                                }
                            }
                            MouseArea {
                                id: shMa
                                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (root.tint === shCard.modelData.id) return;
                                    root.put({ color: shCard.modelData.id }, qsTr("Color changed"), function() {
                                        if (root.on) { nako.play("skip"); nako.sign("heart"); }
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // Row 1B: Personality
        ASection {
            app: root.app; anchorId: "temper"
            title: qsTr("Personality")

            FieldRow {
                text: qsTr("Name")
                Rectangle {
                    width: root.slim ? 140 : 170
                    height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: nameInput.activeFocus ? 2 : 1; color: nameInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: nameInput.forceActiveFocus() }
                    TextInput {
                        id: nameInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter
                        clip: true; selectByMouse: true; maximumLength: 20
                        text: root.mascotName
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 14; weight: 550 }
                        onEditingFinished: {
                            var clean = text.trim();
                            if (clean.length > 0 && clean !== root.mascotName) {
                                root.put({ name: clean }, qsTr("Name saved"), function() {
                                    if (root.on) nako.play("greet");
                                });
                            } else {
                                text = root.mascotName;
                            }
                        }
                    }
                }
            }

            FieldRow {
                text: qsTr("How much Nako talks")
                Segments {
                    even: true
                    pad: 8
                    options: [
                        { id: "quiet", label: qsTr("Quiet now") },
                        { id: "little", label: qsTr("Quiet") },
                        { id: "normal", label: qsTr("Normal") },
                        { id: "much", label: qsTr("Chatty") }
                    ]
                    current: root.talk
                    onPicked: id => {
                        if (id === root.talk) return;
                        root.put({ talk: id }, qsTr("Chattiness updated"), function() {
                            if (root.on && id === "much") { nako.play("laugh"); nako.sign("note"); }
                            else if (root.on) nako.play("nod");
                        });
                    }
                }
            }

            FieldRow {
                text: qsTr("When to appear")
                Segments {
                    even: true
                    pad: 8
                    options: [
                        { id: "never", label: qsTr("Never") },
                        { id: "clear", label: qsTr("Clear desktop") },
                        { id: "always", label: qsTr("Always") }
                    ]
                    current: root.outings
                    onPicked: id => {
                        if (id === root.outings) return;
                        root.put({ outings: id }, qsTr("Appearances updated"));
                    }
                }
            }

            Toggle {
                text: qsTr("Tricks")
                hint: qsTr("Plays little tricks and gestures when idle")
                on: root.m.tricks !== false
                onToggled: root.put({ tricks: !on }, qsTr("Tricks updated"))
            }

            Toggle {
                text: qsTr("Dress for the occasion")
                hint: qsTr("Changes hat or outfit on special dates")
                on: root.m.dress !== false
                onToggled: root.put({ dress: !on }, qsTr("Seasonal outfits updated"))
            }

            FieldRow {
                text: qsTr("Birthday")
                hint: qsTr("Nako wishes you a happy birthday on this day")
                RoundButton {
                    size: 32; soft: true
                    label: root.bdayDay >= 1 ? String(root.bdayDay) : qsTr("Day")
                    onClicked: root.openDayPick(this)
                }
                RoundButton {
                    size: 32; soft: true
                    label: root.bdayMonth >= 1 && root.bdayMonth <= 12 ? root.monthNames()[root.bdayMonth - 1] : qsTr("Month")
                    onClicked: root.openMonthPick(this)
                }
                RoundButton {
                    visible: root.birthday !== ""
                    size: 32; soft: true; icon: "erase"; tip: qsTr("Clear birthday")
                    onClicked: root.put({ birthday: "" }, qsTr("Birthday cleared"))
                }
            }
        }

        // How it sounds: wordless syllables while typing
        ASection {
            app: root.app; anchorId: "sound"
            title: qsTr("How it sounds")

            Toggle {
                text: qsTr("Sound while talking")
                hint: qsTr("A few soft notes as each sentence starts")
                on: root.chirp.on
                onToggled: root.putChirp({ on: !on })
            }

            FieldRow {
                text: qsTr("Sound")
                enabled: root.chirp.on
                below: Grid {
                    width: parent.width
                    columns: width >= 400 ? 4 : 2
                    columnSpacing: 8
                    rowSpacing: 8
                    readonly property real cellW: Math.floor((width - columnSpacing * (columns - 1)) / columns)
                    Repeater {
                        model: [
                            { id: "drop", label: qsTr("Drop") },
                            { id: "crystal", label: qsTr("Glass") },
                            { id: "wood", label: qsTr("Wood") },
                            { id: "whisper", label: qsTr("Whisper") }
                        ]
                        Rectangle {
                            id: chCard
                            required property var modelData
                            readonly property bool chosen: root.chirp.style === modelData.id
                            width: parent.cellW
                            height: 84
                            radius: Theme.r(14)
                            color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.13) : Theme.creamA(chMa.containsMouse ? 0.08 : 0.04)
                            border { width: chosen ? 2 : 1; color: chosen ? Theme.red : Theme.lineA(0.14) }
                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 12
                                spacing: 10
                                Ripple {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    style: chCard.modelData.id
                                    color: chCard.chosen ? Theme.accentText : Theme.cream
                                    playing: chCard.chosen && root.sounding
                                }
                                Say {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    size: 11.5
                                    strong: chCard.chosen ? 700 : 550
                                    color: chCard.chosen ? Theme.accentText : Theme.cream
                                    text: chCard.modelData.label
                                }
                            }
                            MouseArea {
                                id: chMa
                                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: chCard.chosen ? root.hearChirp() : root.putChirp({ style: chCard.modelData.id })
                            }
                        }
                    }
                }
            }

            FieldRow {
                enabled: root.chirp.on
                text: qsTr("Pitch")
                hint: qsTr("Lower or higher")
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, (root.chirp.pitch - 0.6) / 1.2))
                    onMoved: v => root.putChirp({ pitch: Math.round((0.6 + v * 1.2) * 20) / 20 })
                }
            }

            FieldRow {
                enabled: root.chirp.on
                text: qsTr("Volume")
                hint: qsTr("It gets quieter by itself at night")
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: root.chirp.volume
                    onMoved: v => root.putChirp({ volume: Math.round(v * 20) / 20 })
                }
            }

            Toggle {
                text: qsTr("Little noises")
                hint: qsTr("When it comes out, gets poked, gets dizzy or digs into the sand")
                on: root.m.sounds !== false
                onToggled: root.put({ sounds: !on }, qsTr("Nako sounds updated"))
            }
        }

        // Fila 2A: Escucharte
        ASection {
            app: root.app; anchorId: "escucharte"
            title: qsTr("Listening to you")
            stretch: false

            FieldRow {
                visible: !root.engineOk
                text: qsTr("Voice engine unavailable")
                hint: qsTr("This installation does not include Nako’s voice engine.")
            }

            FieldRow {
                visible: root.engineOk
                text: qsTr("Speech recognition")
                hint: root.earReady
                    ? (root.earInfo.bytes > 0 ? qsTr("Ready · %1").arg(Format.human(root.earInfo.bytes)) : qsTr("Done"))
                    : (root.earInfo.bytes > 0 ? Format.human(root.earInfo.bytes) : qsTr("Required to listen to you offline"))
                RoundButton {
                    visible: !root.earReady
                    size: 32; filled: true; icon: "download"
                    enabled: root.downloadingId === ""
                    label: root.downloadingId === "ear" ? qsTr("%1%").arg(root.downloadPct) : qsTr("Download")
                    onClicked: root.downloadVoice("ear")
                }
                RoundButton {
                    visible: root.earReady
                    size: 32; soft: true; icon: "trash"
                    enabled: root.downloadingId === ""
                    label: qsTr("Remove")
                    onClicked: root.removeVoice("ear")
                }
            }

            FieldRow {
                visible: root.engineOk
                enabled: root.earReady
                text: qsTr("Talk to Nako")
                hint: qsTr("Press Meta+H to talk to Nako")
                RoundButton {
                    size: 32; soft: true; icon: "bolt"
                    label: qsTr("Shortcuts")
                    onClicked: root.app.go("shortcuts", "list", true)
                }
            }

            Toggle {
                visible: root.engineOk
                enabled: root.earReady
                text: qsTr("Call by name")
                hint: qsTr("The microphone stays open, everything stays on this device, and it uses about 400 MB.")
                on: root.voiceWake
                onToggled: root.putVoice({ wake: !on }, qsTr("Wake word setting updated"))
            }

            PickRow {
                visible: root.engineOk
                enabled: root.earReady
                text: qsTr("Microphone")
                value: root.currentMicLabel()
                onOpened: from => root.openMicPick(from)
            }
        }

        // Row 2B: Voice
        ASection {
            app: root.app; anchorId: "voice"
            title: qsTr("Read aloud")

            FieldRow {
                visible: !root.engineOk
                text: qsTr("Voice engine unavailable")
                hint: qsTr("This installation does not include Nako’s voice engine.")
            }

            FieldRow {
                visible: root.engineOk
                text: qsTr("When it reads")
                hint: qsTr("A voice that says the words instead of the sound")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "never", label: qsTr("Never") },
                        { id: "voice", label: qsTr("When I speak") },
                        { id: "always", label: qsTr("Always") }
                    ]
                    current: root.voiceTalk
                    onPicked: id => {
                        if (id !== root.voiceTalk) root.putVoice({ talk: id }, qsTr("Voice reply setting updated"));
                    }
                }
            }

            Repeater {
                model: root.engineOk ? root.voiceList : []
                FieldRow {
                    id: vRow
                    required property var modelData
                    readonly property bool ready: modelData.ready === true
                    readonly property bool selected: root.voiceId === modelData.id
                    readonly property bool busy: root.downloadingId === modelData.id
                    text: modelData.name || modelData.id
                    hint: [modelData.accent || modelData.language || "", modelData.bytes > 0 ? Format.human(modelData.bytes) : ""].filter(x => x !== "").join(" · ")

                    RoundButton {
                        visible: !vRow.ready
                        size: 32; soft: true; icon: "download"
                        enabled: root.downloadingId === ""
                        label: vRow.busy ? qsTr("%1%").arg(root.downloadPct) : qsTr("Download")
                        onClicked: root.downloadVoice(vRow.modelData.id)
                    }
                    RoundButton {
                        visible: vRow.ready
                        size: 32
                        filled: vRow.selected
                        soft: !vRow.selected
                        label: vRow.selected ? qsTr("Selected") : qsTr("Choose")
                        onClicked: root.putVoice({ id: vRow.modelData.id }, qsTr("Voice selected"), () => root.speakSample(vRow.modelData.id))
                    }
                    RoundButton {
                        visible: vRow.ready
                        size: 32; soft: true; icon: "play"; tip: qsTr("Listen")
                        onClicked: root.speakSample(vRow.modelData.id)
                    }
                    RoundButton {
                        visible: vRow.ready
                        size: 32; soft: true; icon: "trash"; tip: qsTr("Remove")
                        enabled: root.downloadingId === ""
                        onClicked: root.removeVoice(vRow.modelData.id)
                    }
                }
            }

            FieldRow {
                visible: root.engineOk
                enabled: root.hasLocalVoice || root.serviceKind !== ""
                text: qsTr("Pitch")
                value: root.voicePitch.toFixed(2)
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, (root.voicePitch - 0.6) / 1.2))
                    onMoved: v => {
                        var p = Math.round((0.6 + v * 1.2) * 20) / 20;
                        root.putVoice({ pitch: p }, qsTr("Pitch updated"), () => root.speakSample());
                    }
                }
            }

            FieldRow {
                visible: root.engineOk
                enabled: root.hasLocalVoice || root.serviceKind !== ""
                text: qsTr("Speed")
                value: root.voiceSpeed.toFixed(2) + "×"
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, (root.voiceSpeed - 0.6) / 1.0))
                    onMoved: v => {
                        var sp = Math.round((0.6 + v * 1.0) * 20) / 20;
                        root.putVoice({ speed: sp }, qsTr("Speed updated"), () => root.speakSample());
                    }
                }
            }

            FieldRow {
                visible: root.engineOk
                text: qsTr("Add a custom voice…")
                hint: qsTr("Piper .onnx file with its .json beside it")
                RoundButton {
                    size: 32; soft: true; icon: "plus"; label: qsTr("Choose file")
                    onClicked: root.chooseOwnVoice()
                }
            }

            // Collapsed: external voice service
            FieldRow {
                visible: root.engineOk
                text: qsTr("Use a voice service")
                hint: root.serviceKind === "elevenlabs" ? "ElevenLabs" // untranslated
                    : root.serviceKind === "openai" ? qsTr("OpenAI-compatible")
                    : qsTr("Optional")
                RoundButton {
                    size: 32; soft: true
                    icon: root.serviceOpen ? "up" : "chev"
                    label: root.serviceOpen ? qsTr("Hide") : qsTr("Configure")
                    onClicked: root.serviceOpen = !root.serviceOpen
                }
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen
                hint: qsTr("Only what Nako is about to say is sent, never what it hears.")
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen
                text: qsTr("Service")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "", label: qsTr("None") },
                        { id: "elevenlabs", label: "ElevenLabs" }, // untranslated
                        { id: "openai", label: "OpenAI" } // untranslated
                    ]
                    current: root.serviceKind
                    onPicked: id => {
                        if (id !== root.serviceKind) root.putService({ kind: id });
                    }
                }
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen && root.serviceKind === "openai"
                text: qsTr("Address")
                Rectangle {
                    width: root.slim ? 170 : 210; height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: urlInput.activeFocus ? 2 : 1; color: urlInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: urlInput.forceActiveFocus() }
                    TextInput {
                        id: urlInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                        text: root.service.url || ""
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 13 }
                        onEditingFinished: {
                            var u = text.trim();
                            if (u !== (root.service.url || "")) root.putService({ url: u });
                        }
                    }
                }
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen && root.serviceKind !== ""
                text: qsTr("Service voice")
                Rectangle {
                    width: root.slim ? 150 : 180; height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: sVoiceInput.activeFocus ? 2 : 1; color: sVoiceInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: sVoiceInput.forceActiveFocus() }
                    TextInput {
                        id: sVoiceInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                        text: root.service.voice || ""
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 13 }
                        onEditingFinished: {
                            var v = text.trim();
                            if (v !== (root.service.voice || "")) root.putService({ voice: v });
                        }
                    }
                }
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen && root.serviceKind !== ""
                text: qsTr("Model")
                Rectangle {
                    width: root.slim ? 150 : 180; height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: sModelInput.activeFocus ? 2 : 1; color: sModelInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: sModelInput.forceActiveFocus() }
                    TextInput {
                        id: sModelInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                        text: root.service.model || ""
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 13 }
                        onEditingFinished: {
                            var md = text.trim();
                            if (md !== (root.service.model || "")) root.putService({ model: md });
                        }
                    }
                }
            }

            FieldRow {
                visible: root.engineOk && root.serviceOpen && root.serviceKind !== ""
                text: qsTr("API key")
                hint: root.hasApiKey ? qsTr("An API key is saved") : qsTr("No API key saved")
                Rectangle {
                    width: root.slim ? 120 : 140; height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: keyInput.activeFocus ? 2 : 1; color: keyInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: keyInput.forceActiveFocus() }
                    TextInput {
                        id: keyInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                        echoMode: TextInput.Password
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 13 }
                        onAccepted: {
                            if (text.trim() !== "") { root.saveApiKey(text.trim()); text = ""; }
                        }
                    }
                }
                RoundButton {
                    size: 32; filled: true; label: qsTr("Save")
                    enabled: keyInput.text.trim() !== ""
                    onClicked: { root.saveApiKey(keyInput.text.trim()); keyInput.text = ""; }
                }
                RoundButton {
                    visible: root.hasApiKey
                    size: 32; soft: true; icon: "trash"; tip: qsTr("Delete key")
                    onClicked: root.saveApiKey("")
                }
            }
        }

        // Row 3A: What it announces
        ASection {
            app: root.app; anchorId: "notices"
            title: qsTr("What to alert about")

            FieldRow {
                text: qsTr("Alarms and reminders")
                hint: qsTr("They always ring. Remove them in Clock.")
            }

            Toggle {
                text: qsTr("Low battery")
                on: root.notify.battery !== false
                onToggled: root.putNotify("battery", !on)
            }
            Toggle {
                text: qsTr("Low disk space")
                on: root.notify.disk !== false
                onToggled: root.putNotify("disk", !on)
            }
            Toggle {
                text: qsTr("Network changes")
                on: root.notify.network !== false
                onToggled: root.putNotify("network", !on)
            }
            Toggle {
                text: qsTr("Connected devices")
                on: root.notify.devices !== false
                onToggled: root.putNotify("devices", !on)
            }
            Toggle {
                text: qsTr("Finished downloads")
                on: root.notify.downloads !== false
                onToggled: root.putNotify("downloads", !on)
            }
            Toggle {
                text: qsTr("Updates available")
                on: root.notify.updates !== false
                onToggled: root.putNotify("updates", !on)
            }
            Toggle {
                text: qsTr("Now playing track")
                on: root.notify.music !== false
                onToggled: root.putNotify("music", !on)
            }
            Toggle {
                text: qsTr("Rain on the way")
                hint: qsTr("Uses the city you choose in the “Weather” widget")
                on: root.notify.weather !== false
                onToggled: root.putNotify("weather", !on)
            }
            Toggle {
                text: qsTr("Break reminders")
                on: root.breaks.on === true
                onToggled: root.put({ breaks: { on: !on } }, qsTr("Break reminders updated"))
            }
            FieldRow {
                enabled: root.breaks.on === true
                text: qsTr("How often")
                value: qsTr("%1 min").arg(root.breaks.minutes || 50)
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, ((root.breaks.minutes || 50) - 15) / (180 - 15)))
                    onMoved: v => {
                        var mins = Math.round((15 + v * (180 - 15)) / 5) * 5;
                        root.put({ breaks: { minutes: mins } }, qsTr("Break interval updated"));
                    }
                }
            }
            Toggle {
                text: qsTr("Remind if it is very late")
                hint: qsTr("Reminds you to rest late at night")
                on: root.m.late !== false
                onToggled: root.put({ late: !on }, qsTr("Late-night reminder updated"))
            }
        }

        // Row 3B: Connected accounts (agent and GitHub)
        ASection {
            app: root.app; anchorId: "accounts"
            title: qsTr("Nako’s accounts")
            stretch: false

            FieldRow {
                text: qsTr("Your agent")
                below: Grid {
                    width: parent.width
                    columns: width >= 340 ? 4 : 2
                    columnSpacing: 8
                    rowSpacing: 8
                    readonly property real cellW: Math.floor((width - columnSpacing * (columns - 1)) / columns)

                    Repeater {
                        model: [
                            { id: "", label: qsTr("None") },
                            { id: "claude", label: "Claude" }, // untranslated
                            { id: "codex", label: "Codex" }, // untranslated
                            { id: "other", label: qsTr("Other", "one") }
                        ]
                        Rectangle {
                            id: agCard
                            required property var modelData
                            readonly property bool ok: root.agentReady(modelData.id)
                            readonly property bool chosen: root.agentKind === modelData.id
                            width: parent.cellW
                            height: 56
                            radius: Theme.r(14)
                            opacity: ok ? 1 : 0.48
                            color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.13) : Theme.creamA(agMa.containsMouse && ok ? 0.08 : 0.04)
                            border { width: chosen ? 2 : 1; color: chosen ? Theme.red : Theme.lineA(0.14) }

                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 10
                                spacing: 2
                                Say {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    size: 13
                                    strong: agCard.chosen ? 700 : 580
                                    color: agCard.chosen ? Theme.accentText : Theme.cream
                                    text: agCard.modelData.label
                                }
                                Say {
                                    visible: !agCard.ok
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    quiet: true
                                    size: 10.5
                                    text: qsTr("Not installed")
                                }
                            }
                            MouseArea {
                                id: agMa
                                anchors.fill: parent
                                enabled: agCard.ok
                                hoverEnabled: true
                                cursorShape: agCard.ok ? Qt.PointingHandCursor : Qt.ArrowCursor
                                onClicked: {
                                    if (root.agentKind !== agCard.modelData.id) root.putAgent({ kind: agCard.modelData.id });
                                }
                            }
                        }
                    }
                }
            }

            FieldRow {
                visible: root.agentKind === "other"
                text: qsTr("Command")
                hint: qsTr("Receives the question on standard input")
                Rectangle {
                    width: root.slim ? 160 : 210; height: 34; radius: Theme.r(17)
                    color: Theme.creamA(0.08)
                    border { width: agCmdInput.activeFocus ? 2 : 1; color: agCmdInput.activeFocus ? Theme.red : Theme.lineA(0.14) }
                    Text {
                        visible: agCmdInput.text.length === 0
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: Text.AlignVCenter
                        text: "ollama run llama3" // untranslated
                        color: Theme.fade(Theme.muted, 0.72)
                        elide: Text.ElideRight
                        font { family: Theme.ui; pixelSize: 13 }
                    }
                    HoverHandler { cursorShape: Qt.IBeamCursor }
                    TapHandler { onTapped: agCmdInput.forceActiveFocus() }
                    TextInput {
                        id: agCmdInput
                        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                        verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true; maximumLength: 200
                        text: root.agentCommand
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                        font { family: Theme.ui; pixelSize: 13 }
                        onEditingFinished: {
                            var cmd = text.trim();
                            if (cmd !== root.agentCommand) root.putAgent({ command: cmd }, qsTr("Agent command saved"));
                        }
                    }
                }
            }

            Toggle {
                enabled: root.agentKind !== ""
                text: qsTr("Ask permission every time")
                on: root.agentAsk
                onToggled: root.putAgent({ ask: !on }, qsTr("Agent permission updated"))
            }

            FieldRow {
                hint: qsTr("Only the phrase is sent, with no access to your files.")
            }

            Toggle {
                enabled: root.ghReady
                text: qsTr("Notify about my PRs")
                hint: root.ghReady
                    ? qsTr("GitHub connected. Read-only.")
                    : (!root.ghInfo.has ? qsTr("Install gh and run gh auth login. Read-only.") : qsTr("Run gh auth login to connect your account. Read-only."))
                on: root.notify.github === true
                onToggled: root.putNotify("github", !on)
            }

            FieldRow {
                visible: !root.ghReady
                text: "gh auth login" // untranslated
                hint: qsTr("Run this command in the terminal and reopen Mascot")
                RoundButton {
                    size: 32; soft: true; icon: "copy"; label: qsTr("Copy")
                    onClicked: {
                        copier.text("gh auth login"); // untranslated
                        root.app.toast.show(qsTr("Command copied"), false);
                    }
                }
            }
        }

        // Row 4A: focus sessions and what it remembers
        ASection {
            app: root.app; anchorId: "company"
            title: qsTr("Focus and memory")

            FieldRow {
                text: qsTr("Each session lasts")
                hint: qsTr("Say “let's study”: it mutes notifications and starts reading")
                value: qsTr("%1 min").arg(root.stints.minutes)
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, (root.stints.minutes - 10) / (120 - 10)))
                    onMoved: v => root.put({ focus: { minutes: Math.round((10 + v * (120 - 10)) / 5) * 5 } }, qsTr("Focus updated"))
                }
            }
            FieldRow {
                text: qsTr("And the break")
                value: qsTr("%1 min").arg(root.stints.rest)
                Vessel {
                    width: root.slim ? 110 : 140
                    live: false
                    value: Math.max(0, Math.min(1, (root.stints.rest - 1) / (30 - 1)))
                    onMoved: v => root.put({ focus: { rest: Math.round(1 + v * (30 - 1)) } }, qsTr("Focus updated"))
                }
            }
            Toggle {
                text: qsTr("Tell me what happened while I was away")
                hint: qsTr("Notifications and downloads you missed")
                on: root.m.away !== false
                onToggled: root.put({ away: !on }, qsTr("Nako notifications updated"))
            }
            FieldRow {
                text: qsTr("What it remembers")
                hint: root.memories.length ? "" : qsTr("Nothing yet. Say “remember that the key is in the drawer”")
                value: root.memories.length ? root.memories.length : ""
                below: Column {
                    visible: root.memories.length > 0
                    width: parent.width
                    spacing: 4
                    Repeater {
                        model: root.memories.slice(0, 30)
                        Item {
                            id: mem
                            required property var modelData
                            readonly property bool going: root.goingId === modelData.id
                            width: parent.width
                            height: Math.max(40, memText.implicitHeight + 16)
                            Rectangle { anchors.fill: parent; radius: Theme.r(12); color: Theme.creamA(0.05) }
                            Say {
                                id: memText
                                anchors { left: parent.left; leftMargin: 12; right: memBin.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                                text: mem.modelData.text; wrapMode: Text.Wrap; maximumLineCount: 3
                            }
                            RoundButton {
                                id: memBin
                                anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
                                size: 32; danger: true; icon: "trash"; label: mem.going ? qsTr("Forget it?") : ""; tip: qsTr("Forget")
                                onClicked: if (mem.going) root.forget(mem.modelData.id); else { root.goingId = mem.modelData.id; calm.restart(); }
                            }
                        }
                    }
                }
            }
        }

        // Row 4B: Ask it things + Privacy
        ASection {
            app: root.app; anchorId: "request"
            title: qsTr("Ask Nako")
            stretch: false

            Repeater {
                model: root.examples
                FieldRow {
                    id: exRow
                    required property string modelData
                    text: modelData
                    RoundButton {
                        size: 32; soft: true; icon: "copy"; tip: qsTr("Copy phrase")
                        onClicked: {
                            copier.text(exRow.modelData);
                            root.app.toast.show(qsTr("Phrase copied"), false);
                        }
                    }
                    RoundButton {
                        size: 32; filled: true; icon: "play"; tip: qsTr("Try now")
                        onClicked: root.askNako(exRow.modelData)
                    }
                }
            }

            FieldRow {
                text: qsTr("Privacy")
                hint: root.serviceKind !== ""
                    ? qsTr("Works offline, and everything it notes or hears stays on this computer. If you use a voice service, only what Nako says is sent to it.")
                    : qsTr("Works offline and everything it notes or hears stays on this computer.")
            }
        }
    }
}
