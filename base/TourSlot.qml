// The tour, drawn: the screen dimmed with a spotlight hole, and Nako standing on its card. Between nearby spots it walks;
// if it is far, it digs into the sand and pops up there. What is shown is the real desktop: where a step asks to try something, clicks pass through.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako

PanelWindow {
    id: root
    required property var nakar
    readonly property var tour: nakar.tour
    readonly property var brain: nakar.mascot
    readonly property var c: nakar.theme.colors
    readonly property bool still: brain.still
    readonly property real fs: nakar.prefs.fontScale
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "nakar-know"
    WlrLayershell.keyboardFocus: tour.showing && nakar.launcherOpen ? WlrKeyboardFocus.None : WlrKeyboardFocus.Exclusive      // you can actually type in the launcher
    // Where a step asks to try something, clicks reach what is underneath
    mask: Region { item: all; Region { intersection: Intersection.Subtract; x: root.through ? root.aim.x : 0; y: root.through ? root.aim.y : 0; width: root.through ? root.aim.width : 0; height: root.through ? root.aim.height : 0 } }
    readonly property bool through: hasAim && !!tour.now.done && !gone

    // ── the spotlight: measures what is really there and the light follows it ──
    property rect aim: Qt.rect(width / 2, height / 2, 0, 0)
    property bool hasAim: false
    function look() {
        const z = tour.where()
        if (!z || z.width < 2) { hasAim = false; return }
        const m = 8, r = Qt.rect(z.x - m, z.y - m, z.width + 2 * m, z.height + 2 * m)
        if (!hasAim || Math.abs(r.x - aim.x) + Math.abs(r.y - aim.y) + Math.abs(r.width - aim.width) + Math.abs(r.height - aim.height) > 1) aim = r
        hasAim = true
    }
    Timer { interval: 110; repeat: true; running: true; triggeredOnStart: true; onTriggered: root.look() }
    // While what is lit moves or opens, the light goes with it on every frame instead of arriving later
    property int awake: 0
    onAimChanged: awake = 40
    Connections { target: root.tour; function onShowingChanged() { root.awake = 90 } function onStepChanged() { root.awake = 40 } }
    FrameAnimation {
        running: root.awake > 0 && !root.gone
        onTriggered: {
            root.awake--; root.look()
            const a = root.aim, k = root.still ? 1 : 1 - Math.exp(-Math.min(.05, frameTime) / (root.tour.showing ? .035 : .13)), to = (from, x) => Math.abs(x - from) < .3 ? x : from + (x - from) * k
            light.hx = to(light.hx, a.x); light.hy = to(light.hy, a.y); light.hw = to(light.hw, a.width); light.hh = to(light.hh, a.height)
        }
    }
    onGoneChanged: if (!gone) root.lands()
    function lands() { light.hx = aim.x; light.hy = aim.y; light.hw = aim.width; light.hh = aim.height }
    onHasAimChanged: if (hasAim && !tour.showing) lands()

    property bool gone: true                 // has not entered yet, or has already said goodbye
    Item { id: all; anchors.fill: parent }
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onClicked: typist.finish(); onWheel: w => w.accepted = true }
    ShaderEffect {
        id: light
        anchors.fill: parent
        opacity: root.gone ? 0 : 1
        Behavior on opacity { enabled: !root.still; NumberAnimation { duration: 420; easing.type: Easing.InOutQuad } }
        property real hx: 0
        property real hy: 0
        property real hw: 0
        property real hh: 0
        property real dark: root.tour.now.dim ?? .66
        Behavior on dark { enabled: !root.still; NumberAnimation { duration: 500 } }
        property real lighting: root.hasAim ? 1 : 0
        Behavior on lighting { enabled: !root.still; NumberAnimation { duration: 380 } }
        property real curve: Math.min(34, hh / 2)
        property real late: 0
        property vector2d measure: Qt.vector2d(width, height)
        property vector4d hole: Qt.vector4d(hx, hy, hw, hh)
        property color shade: root.c.accent
        fragmentShader: "shaders/focus.frag.qsb"
        // Calls a few times and then stops: does not stay running
        SequentialAnimation {
            running: root.tour.waiting && root.hasAim && !root.still && !root.travelling
            loops: 6
            PauseAnimation { duration: 300 }
            NumberAnimation { target: light; property: "late"; from: 0.01; to: 1; duration: 1100; easing.type: Easing.OutQuad }
            PropertyAction { target: light; property: "late"; value: 0 }
        }
    }

    // ── where to place the card: next to the light, wherever it fits best ──
    readonly property int tall: 112          // Nako, standing on top
    readonly property int gap: 26
    readonly property point spot: {
        const w = card.width, h = card.height, W = width, H = height, a = aim, e = 16
        if (!hasAim) return Qt.point((W - w) / 2, tour.now.id === "hello" || tour.now.id === "end" ? (H - h + tall) / 2 : H - h - Math.max(100, H * .13))
        const cx = Math.max(e, Math.min(W - w - e, a.x + a.width / 2 - w / 2)), cy = Math.max(tall + e, Math.min(H - h - e, a.y + a.height / 2 - (h - tall) / 2))
        if (H - a.y - a.height - gap - e >= h + tall) return Qt.point(cx, a.y + a.height + gap + tall)
        if (a.y - gap - e >= h + tall) return Qt.point(cx, a.y - gap - h)
        if (a.x - gap - e >= w) return Qt.point(a.x - gap - w, cy)
        if (W - a.x - a.width - gap - e >= w) return Qt.point(a.x + a.width + gap, cy)
        return Qt.point(a.x > W / 2 ? e : W - w - e, H - h - e)
    }
    property bool travelling: false
    property point stand: Qt.point(0, 0)
    property bool jump: true
    onSpotChanged: if (!travelling && !gone) settle.restart()
    // The lit item may still be opening: wait until its position is known before speaking
    Timer { id: settle; interval: root.tour.showing ? 330 : 90; onTriggered: { root.look(); root.move() } }
    function move() {
        if (travelling || gone) return
        const far = Math.hypot(spot.x - stand.x, spot.y - stand.y)
        if (far < 2) return speak()
        if (still) { stand = spot; return speak() }
        if (far > 330) return dive()
        rig.facing = spot.x > stand.x ? 1 : -1; if (Math.abs(spot.x - stand.x) > 40) { rig.pace = 1; rested.restart() }
        stand = spot; speak()
    }
    Timer { id: rested; interval: 420; onTriggered: rig.pace = 0 }
    // Far away: burrows down and pops up where needed
    function dive() { travelling = true; saying = ""; marks = []; rig.play("sink"); brain.cue("sinks"); under.restart() }
    Timer { id: under; interval: rig.lengths.sink * 1000 / rig.haste - 40; onTriggered: { sheet.shown = false; surface.restart() } }
    Timer { id: surface; interval: 240; onTriggered: { root.jump = true; root.stand = root.spot; root.jump = false; sheet.shown = true; root.travelling = false; rig.play("emerge"); root.brain.cue("sprouts"); up.restart() } }
    Timer { id: up; interval: rig.lengths.emerge * 600 / rig.haste; onTriggered: root.speak() }

    // ── what it says ──
    property int said: 0
    property string saying: ""
    property var marks: []
    readonly property var whole: Emphasis.parse(tour.text)
    function speak() {
        if (saying === whole.plain) return
        saying = whole.plain; marks = whole.marks; said++
        gesture.restart()
        if (tour.step > 0) Sound.play("step")
    }
    Timer {
        id: gesture
        interval: 60
        onTriggered: {
            const s = root.tour.now
            if (root.tour.showing) { rig.play("celebrate"); rig.sign("done"); return }
            if (s.sign) rig.sign(s.sign)
            if (s.act !== "point") return rig.play(s.act)
            rig.play(root.aim.x + root.aim.width / 2 < root.stand.x + rig.x + rig.width / 2 ? "pointL" : "point")
        }
    }
    Connections {
        target: root.tour
        function onTextChanged() { settle.restart(); if (!root.travelling) root.brain.unutter() }
        function onLeaving() { root.brain.unutter(); if (root.still) { root.gone = true; bye.interval = 1 } else { rig.play("sink"); root.brain.cue("sinks"); bye.interval = rig.lengths.sink * 1000 / rig.haste - 20 } bye.restart() }
    }
    Timer { id: bye; onTriggered: { if (root.gone) return root.tour.end(); root.gone = true; sheet.shown = false; interval = 440; restart() } }
    // Enters: screen dims, and it pops out of the sand in the middle
    Component.onCompleted: { look(); enter.start() }
    Timer { id: enter; interval: 120; onTriggered: { root.gone = false; root.stand = root.spot; Qt.callLater(() => root.jump = false); sheet.shown = true; if (root.still) root.speak(); else { root.travelling = true; rig.buried = true; first.start() } } }
    Timer { id: first; interval: 480; onTriggered: { root.travelling = false; rig.play("emerge"); root.brain.cue("sprouts"); up.restart() } }

    // ── the card and Nako ──
    Item {
        id: sheet
        property bool shown: false
        x: Math.round(root.stand.x); y: Math.round(root.stand.y)
        width: card.width; height: card.height
        opacity: shown ? 1 : 0; scale: shown ? 1 : .94; transformOrigin: Item.Center
        Behavior on opacity { enabled: !root.still; NumberAnimation { duration: 200 } }
        Behavior on scale { enabled: !root.still; NumberAnimation { duration: 260; easing.type: Easing.OutBack } }
        Behavior on x { enabled: !root.jump && !root.still; NumberAnimation { duration: 420; easing.type: Easing.InOutCubic } }
        Behavior on y { enabled: !root.jump && !root.still; NumberAnimation { duration: 420; easing.type: Easing.InOutCubic } }

        Rectangle {
            id: card
            // If the lit area takes up almost the full height, the card narrows to fit beside it
            readonly property real beside: Math.max(root.aim.x, root.width - root.aim.x - root.aim.width) - root.gap - 16
            readonly property bool squeezed: root.hasAim && Math.max(root.aim.y, root.height - root.aim.y - root.aim.height) < 330 && beside >= 236
            width: Math.min(root.width - 32, squeezed ? beside : 9999, Math.round((root.tour.now.id === "background" ? 620 : 520) * Math.min(1.2, root.fs)))
            height: body.height + 24 + 18
            radius: Math.min(28, Math.max(8, root.nakar.theme.radius + 4)); color: root.c.raised
            border { width: 1; color: Qt.alpha(root.c.text, .10) }
            Column {
                id: body
                x: 24; y: 24; width: parent.width - 48; spacing: 18
                Item {
                    width: parent.width; height: full.implicitHeight
                    Text { id: full; opacity: 0; width: parent.width; textFormat: Text.StyledText; text: Emphasis.rich(root.whole.plain, root.whole.marks, 1e6, root.c.accent); wrapMode: Text.WordWrap; font: words.font }
                    Text { id: words; width: parent.width; text: Emphasis.rich(root.saying, root.marks, typist.shown, root.c.accent); textFormat: Text.StyledText; wrapMode: Text.WordWrap; color: root.c.text; lineHeight: 1.12; font { family: root.nakar.theme.font; pixelSize: Math.round(17 * root.fs); weight: 540 } }
                    Typing { id: typist; text: root.saying; turn: root.said; open: root.said > 0; instant: root.still; onBegan: root.brain.utter(text); onStressed: mark => rig.stress(mark) }
                }
                Loader {
                    width: parent.width
                    readonly property string id: root.tour.now.id
                    active: ["nako", "mode", "background", "keys"].includes(id); visible: active
                    sourceComponent: ({nako: nakoPage, mode: modePage, background: wallPage, keys: keysPage})[id] ?? null
                }
                // Always at hand: exit, back, and next
                Item {
                    id: foot
                    width: parent.width; height: 40
                    readonly property bool first: root.tour.step === 0
                    readonly property bool last: root.tour.step === root.tour.steps.length - 1
                    RoundButton { id: skip; x: -10; size: 40; label: foot.first ? qsTr("Not now") : foot.last ? qsTr("Find my apps") : qsTr("Skip"); ink: root.c.muted; onClicked: { if (foot.last) root.nakar.launch("welcome", "programs"); root.tour.stop() } }
                    Row {
                        anchors.centerIn: parent; spacing: 6
                        visible: !foot.first && !foot.last && foot.width > 380
                        Repeater {
                            model: root.tour.steps.length - 2
                            Rectangle {
                                required property int index
                                readonly property bool on: index === root.tour.step - 1
                                anchors.verticalCenter: parent.verticalCenter
                                width: on ? 18 : 6; height: 6; radius: 3; color: on ? root.c.accent : Qt.alpha(root.c.text, index < root.tour.step ? .34 : .16)
                                Behavior on width { enabled: !root.still; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
                            }
                        }
                    }
                    Row {
                        anchors.right: parent.right; spacing: 8
                        RoundButton { visible: !foot.first && !foot.last; size: 40; soft: true; icon: "back"; tip: qsTr("Back"); onClicked: root.tour.back() }
                        RoundButton { size: 40; filled: !root.tour.waiting; soft: root.tour.waiting; label: foot.first ? qsTr("Let's go!") : foot.last ? qsTr("Get started") : root.tour.waiting ? qsTr("Open it for me") : qsTr("Next"); onClicked: root.forward() }
                    }
                }
            }
        }
        Nako {
            id: rig
            size: 88
            x: Math.round(card.width * .5 - width / 2 - (card.width > 400 ? card.width * .3 : 0)); y: -height + 5
            look: root.brain.look; tone: root.brain.tone; shine: root.brain.shine; wear: root.brain.wear.filter(w => kinds[w] && kinds[w][0] !== "hand" && kinds[w][0] !== "other")
            mood: root.tour.now.mood ?? "normal"; still: root.still; pause: 1.4; haste: 1.25; sandy: true
            talking: typist.mouthing
            gaze: root.hasAim ? Qt.point(Math.max(-1, Math.min(1, (root.aim.x + root.aim.width / 2 - root.stand.x - x - width / 2) / 260)), Math.max(-1, Math.min(1, (root.aim.y + root.aim.height / 2 - root.stand.y - y) / 220))) : Qt.point(.35, typist.typing ? .3 : .55)
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: m => { rig.push((width / 2 - m.x) / width * 1.4, .4); rig.play("tap"); root.brain.cue("tap") } }
        }
    }

    // A button click or Enter: if still typing, finish the sentence first
    function forward() { if (typist.typing && saying === whole.plain) typist.finish(); tour.next() }
    Shortcut { sequence: "Escape"; onActivated: root.tour.stop() }
    Shortcut { sequences: ["Return", "Enter", "Right"]; enabled: !root.naming; onActivated: root.forward() }
    Shortcut { sequence: "Left"; enabled: !root.naming; onActivated: root.tour.back() }
    property bool naming: false              // typing the name

    // ── the pages where the user chooses ──
    component Chip: Rectangle {
        id: chip
        property bool on: false
        property alias hot: over.containsMouse
        signal picked()
        radius: Math.min(16, Math.max(6, root.nakar.theme.radius - 6))
        color: on ? Qt.alpha(root.c.accent, .16) : Qt.alpha(root.c.text, over.containsMouse ? .09 : .05)
        border { width: on ? 2 : 1; color: on ? root.c.accent : Qt.alpha(root.c.text, .10) }
        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: chip.picked() }
    }
    component Label: Say { color: root.c.text; size: 13 * root.fs }
    Component {
        id: nakoPage
        Column {
            spacing: 14
            // The theme's color is only offered apart when it is not already one of Nako's own
            readonly property string same: { const own = "" + Colors.tone(root.brain.own.color ?? "theme", root.c.accent); return Colors.ids.find(i => Qt.colorEqual(Colors.all[i], own)) ?? "" }
            readonly property var choices: ["theme"].concat(Colors.ids.filter(i => i !== same))
            readonly property int cell: (width - (choices.length - 1) * 8) / choices.length
            Rectangle {
                width: parent.width; height: 44; radius: Math.min(height / 2, root.nakar.theme.radius)
                color: Qt.alpha(root.c.text, .05); border { width: name.activeFocus ? 2 : 1; color: name.activeFocus ? root.c.accent : Qt.alpha(root.c.text, .14) }
                Label { id: hint; x: 16; anchors.verticalCenter: parent.verticalCenter; text: qsTr("My name is"); quiet: true; color: root.c.muted; size: 15 }
                HoverHandler { cursorShape: Qt.IBeamCursor }
                TapHandler { onTapped: name.forceActiveFocus() }
                TextInput {
                    id: name
                    anchors { left: hint.right; leftMargin: 8; right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                    text: root.brain.cfg.name; maximumLength: 20; selectByMouse: true; clip: true
                    color: root.c.text; selectionColor: root.c.accent; selectedTextColor: root.c.onAccent; font { family: root.nakar.theme.font; pixelSize: 16; weight: 640 }
                    onActiveFocusChanged: root.naming = activeFocus
                    onTextEdited: if (text.trim()) naming.restart()
                    onAccepted: { focus = false; rig.play("celebrate") }
                    Timer { id: naming; interval: 500; onTriggered: root.tour.put({name: name.text.trim()}) }
                    Component.onDestruction: root.naming = false
                }
            }
            Row {
                spacing: 8
                Repeater {
                    model: parent.parent.choices
                    Chip {
                        required property string modelData
                        width: parent.parent.cell; height: 64
                        on: root.brain.cfg.color === modelData || modelData === "theme" && root.brain.cfg.color === parent.parent.same
                        onPicked: { root.tour.put({color: modelData}); rig.play("skip") }
                        Nako { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 12 } size: 36; still: true; live: false; shadow: false; look: root.brain.look; tone: Colors.tone(modelData === "theme" ? root.brain.own.color ?? "theme" : modelData, root.c.accent); shine: Colors.shine(tone) }
                    }
                }
            }
            Row {
                spacing: 8
                readonly property var chirp: root.brain.cfg.chirp
                Repeater {
                    model: [{id: "drop", label: qsTr("Drop")}, {id: "crystal", label: qsTr("Glass")}, {id: "wood", label: qsTr("Wood")}, {id: "whisper", label: qsTr("Whisper")}, {id: "", label: qsTr("No audio")}]
                    Chip {
                        id: tune
                        required property var modelData
                        readonly property var chirp: root.brain.cfg.chirp
                        width: (parent.parent.width - 4 * 8) / 5; height: 72
                        on: modelData.id ? chirp.on && chirp.style === modelData.id : !chirp.on
                        onPicked: {
                            if (!modelData.id) { root.tour.put({chirp: {on: false}}); root.brain.unutter(); return rig.play("nod") }
                            root.tour.put({chirp: {on: true, style: modelData.id}}); root.brain.taste(qsTr("Hi! How do I sound?"), modelData.id); rig.play("laugh"); sample.restart()
                        }
                        Timer { id: sample; interval: 1100 }
                        Ripple { visible: tune.modelData.id !== ""; anchors.horizontalCenter: parent.horizontalCenter; y: 14; height: 24; style: tune.modelData.id || "drop"; color: tune.on ? root.c.accent : root.c.text; playing: sample.running }
                        VIcon { visible: tune.modelData.id === ""; anchors.horizontalCenter: parent.horizontalCenter; y: 15; name: "mute"; size: 22; color: tune.on ? root.c.accent : root.c.text }
                        Label { anchors { bottom: parent.bottom; bottomMargin: 10 } width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 12; strong: tune.on ? 680 : 540; text: tune.modelData.label }
                    }
                }
            }
        }
    }
    Component {
        id: modePage
        Row {
            spacing: 10
            Repeater {
                model: [{id: "light", icon: "sun", label: qsTr("Light")}, {id: "dark", icon: "moon", label: qsTr("Dark")}, {id: "auto", icon: "clock", label: qsTr("By time of day")}]
                Chip {
                    id: mode
                    required property var modelData
                    width: (parent.width - 20) / 3; height: 84
                    on: root.nakar.mode.chosen === modelData.id
                    onPicked: { root.nakar.mode.set(modelData.id); rig.play(modelData.id === "dark" ? "stretch" : "celebrate") }
                    VIcon { anchors.horizontalCenter: parent.horizontalCenter; y: 16; name: mode.modelData.icon; size: 26; color: mode.on ? root.c.accent : root.c.text }
                    Label { anchors { bottom: parent.bottom; bottomMargin: 14 } width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 13.5; strong: mode.on ? 680 : 560; text: mode.modelData.label }
                }
            }
        }
    }
    Component {
        id: wallPage
        Grid {
            id: walls
            columns: 3; spacing: 10
            Repeater {
                model: root.nakar.wallpaper.list.slice(0, 6)
                Item {
                    id: wall
                    required property var modelData
                    required property int index
                    readonly property string id: "theme:" + modelData.id
                    readonly property string picture: root.nakar.mode.dark && modelData.night ? modelData.night : modelData.day
                    readonly property bool on: root.nakar.wallpaper.chosen === id || !root.nakar.wallpaper.chosen && index === 0
                    width: (walls.width - 20) / 3; height: Math.round(width * .56)
                    RoundImage { anchors.fill: parent; radius: 14; pixels: 360; seed: wall.modelData.name; source: picture.replace(/\.(mp4|webm)$/i, ".jpg"); readonly property string picture: wall.picture }
                    Rectangle { anchors.fill: parent; radius: 14; color: "transparent"; border { width: wall.on ? 3 : 1; color: wall.on ? root.c.accent : Qt.alpha(root.c.text, touch.containsMouse ? .4 : .14) } }
                    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.nakar.wallpaper.set(wall.id); rig.play("clap") } }
                }
            }
        }
    }
    Component {
        id: keysPage
        Column {
            spacing: 4
            Repeater {
                model: [[qsTr("Open Start and search"), "Win"], [qsTr("See all windows"), "Win Tab"], [qsTr("Snap the window to one side"), "Win ←"], [qsTr("Capture part of the screen"), "Win Shift S"], [qsTr("Ask me something out loud"), "Win H"]]      // untranslated: the keys
                Item {
                    required property var modelData
                    width: parent.width; height: 38
                    Label { anchors.verticalCenter: parent.verticalCenter; width: parent.width - caps.width - 10; text: parent.modelData[0]; size: 15 }
                    KeyCaps { id: caps; anchors { right: parent.right; verticalCenter: parent.verticalCenter } keys: parent.modelData[1] }
                }
            }
        }
    }
}
