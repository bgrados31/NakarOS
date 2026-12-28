import QtQuick

// Nako inside a bar that expands, like the island. Rests small in its spot and, when called or with something to say, the bar grows
// to `wide` × `high` and Nako grows inside it: no window swap. Placed by the theme filling the expanding slot.
//   room      space to leave free while resting      restX   where it rests
//   open      space needs to open for it             writing   wants keyboard focus
Item {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    readonly property bool stage: true
    property real tall: 40                   // height of the collapsed bar
    property real restX: 0
    property bool ready: visible             // the bar can expand for it
    readonly property bool home: brain.enabled && !brain.touring && (!brain.out || brain.hosted)
    readonly property bool open: brain.enabled && brain.out && brain.hosted
    readonly property bool talk: open && (brain.speech !== null || brain.field || brain.voice.listening)
    readonly property bool writing: open && (brain.field || brain.attended)
    // The keys went to another window: whoever was talking to it has moved on
    readonly property bool attentive: Window.active
    onAttentiveChanged: if (!attentive && writing) elsewhere.restart(); else elsewhere.stop()
    Timer { id: elsewhere; interval: 160; onTriggered: if (root.writing && !root.attentive) root.brain.leftAlone() }
    readonly property real restSize: Math.round(tall * .68)
    readonly property real room: home || sinking ? Math.round(restSize * 1.3) : 0
    readonly property int pad: 18
    readonly property real bigSize: 64
    readonly property real wide: talk ? pad + bigSize * 1.3 + 16 + words.wanted + pad + 4 : 176
    readonly property real high: talk ? Math.max(bigSize + 46, words.implicitHeight + pad * 2) : 118

    // ── what the head asks of the body (same as MascotSlot) ──
    readonly property bool landed: open && risen
    property bool risen: false
    readonly property bool busy: rig.gesture !== "" && ["look", "antenna", "claw", "breathe", "curious", "roam", "scratch", "bubbles"].indexOf(rig.gesture) < 0
    readonly property real px: 0
    readonly property real h: 0
    function act(gesture) { rig.play(gesture) }
    function sign(id) { rig.sign(id) }
    function stress(mark) { rig.stress(mark) }
    readonly property string symbol: rig.symbol || rig.lastSymbol
    readonly property bool drawn: rig.bare
    function focusField() { words.focusField() }
    function stay() {}
    function back() {}
    function leave(f) { f() }
    function toCenter() { rig.play("celebrate") }
    function treasure(f) { brain.outside(b => b.treasure(f)) }
    function wander(f) { brain.outside(b => b.wander(f)) }
    function peek() { brain.outside(b => b.peek()) }
    function trip(f) { brain.outside(b => b.trip(f)) }
    function floatAbout() { brain.outside(b => b.floatAbout()) }
    // Things happening on the computer amuse it even while resting
    function react(what) { if (home && !open && !brain.still && !brain.nakar.notices.quiet) rig.play(({music: "dance", load: "celebrate", sound: "nod", shine: "curious", red: "look", error: "scare"})[what] ?? "look") }

    // Goes down to the desktop by digging into the bar's sand, and comes back by emerging from it
    property bool sinking: false
    onHomeChanged: {
        if (!home) { if ((brain.touring || brain.out && !brain.hosted && brain.arrival === "sandy") && brain.enabled && !brain.still && visible) { sinking = true; rig.haste = 1.25; rig.play("sink"); brain.cue("sinks") } return }
        sinking = false; rig.haste = 1
        if (brain.sandy && !brain.still) { rig.buried = true; rig.play("emerge"); brain.cue("sprouts") } else rig.free()
        brain.sandy = false
    }
    Component.onCompleted: brain.nest = root
    Component.onDestruction: { if (brain.nest === root) brain.nest = null; if (brain.body === root) brain.body = null }
    onOpenChanged: {
        if (open) { brain.body = root; up.restart(); if (rig.gesture === "") rig.bump(-3) }
        else { risen = false; up.stop(); if (brain.body === root) brain.body = null; rig.bump(2.5) }
    }
    Timer { id: up; interval: 260; onTriggered: { root.risen = true; if (root.brain.field) words.focusField() } }

    HoverHandler { id: pointer; enabled: root.home }
    readonly property point look: {
        if (!pointer.hovered) return talk && !brain.field ? Qt.point(.75, -.1) : talk ? Qt.point(.7, .5) : Qt.point(0, 0)
        const p = pointer.point.position, far = open ? 70 : 40
        return Qt.point(Math.max(-1, Math.min(1, (p.x - rig.x - rig.width / 2) / far)), Math.max(-1, Math.min(1, (p.y - rig.y - rig.height * .3) / (far * .6))))
    }

    component Spring: SpringAnimation { spring: 4.2; damping: .36; epsilon: .2 }
    Body {
        id: rig
        nakar: root.nakar; nested: rests
        readonly property bool rests: !root.open
        visible: root.home || root.sinking
        onDone: g => { if (g === "sink") { root.sinking = false; rig.buried = false } }
        size: rests ? root.restSize : root.bigSize
        x: rests ? root.restX : root.talk ? root.pad : (root.wide - width) / 2
        // Stands on the bar's floor: as it grows or shrinks, moves with it
        property real floor: rests ? 5 : root.talk ? Math.max(12, (root.high - root.bigSize) / 2 - 18) : 16
        y: root.height - size - floor
        Behavior on size { enabled: !root.brain.still; Spring {} }
        Behavior on x { enabled: !root.brain.still; Spring {} }
        Behavior on floor { enabled: !root.brain.still; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        look: root.brain.look; tone: root.brain.tone; shine: root.brain.shine
        shadow: false; claws: rests ? .72 : 1; pause: rests ? 4 : 1; settles: rests; resting: root.nakar.effort.resting
        live: (root.home || root.sinking) && root.visible; still: root.brain.still
        working: root.brain.working
        wear: rests ? root.brain.wear.filter(w => kinds[w] && kinds[w][0] !== "hand" && kinds[w][0] !== "other" || w === "book") : working ? root.brain.wear.filter(w => w !== "magnifier") : root.brain.wear
        mood: rests && root.nakar.notices.quiet && !root.brain.focus.on ? "asleep" : root.brain.mood
        talking: root.brain.voice.speaking || words.mouthing; mouthOpen: root.brain.voice.speaking ? root.brain.voice.mouth : -1
        gaze: root.look
        MouseArea {
            id: touch
            anchors { fill: parent; margins: -3 }
            acceptedButtons: Qt.LeftButton | Qt.RightButton; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; preventStealing: true
            property point from
            property bool pulled: false
            property int turns: 0
            property int way: 0
            property real was: 0
            property double since: 0
            onEntered: if (rig.rests && !rig.gesture) rig.play("nod")
            onPressed: m => { from = Qt.point(m.x, m.y); pulled = false }
            onPositionChanged: m => {
                if (pressedButtons & Qt.LeftButton) {       // pulling it downward brings it out to the desktop
                    if (!pulled && m.y - from.y > 34) { pulled = true; root.brain.called = true; root.brain.outside(b => b.act("scare"), "quick") }
                    return
                }
                const dir = Math.sign(m.x - was), now = Date.now()
                if (now - since > 2200) { since = now; turns = 0 }
                if (dir && dir !== way) { way = dir; turns++ }
                was = m.x
                if (turns >= 6 && !rig.gesture && !rig.rests) { turns = 0; root.brain.petted() }
            }
            onClicked: m => {
                if (pulled) return
                if (m.button === Qt.RightButton) return root.brain.menu()
                if (rig.rests) return root.brain.summon()
                rig.push((width / 2 - m.x) / width * 1.6, .5); root.brain.poked()
            }
        }
    }
    Chat {
        id: words
        nakar: root.nakar; open: root.talk
        visible: opacity > 0; opacity: root.talk ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: root.talk ? 200 : 90 } }
        x: root.pad + root.bigSize * 1.3 + 16; y: Math.round((root.high - implicitHeight) / 2)
        width: wanted; height: implicitHeight
    }
    // Focus session progress, under its feet
    Rectangle {
        visible: root.brain.focus.on && root.home && !root.open
        x: rig.x; y: root.height - 4; width: rig.width; height: 2; radius: 1; color: Qt.alpha(root.nakar.theme.colors.text, .18)
        Rectangle { width: parent.width * root.brain.focus.done; height: 2; radius: 1; color: root.nakar.theme.colors.accent }
    }
    // A file brought near it: grows to catch it
    DropArea {
        anchors.fill: parent; keys: ["text/uri-list"]; enabled: root.brain.enabled && !root.brain.blocked
        onEntered: d => { d.accept(Qt.CopyAction); root.brain.errands.near(true) }
        onExited: root.brain.errands.near(false)
        onDropped: d => { d.accept(Qt.CopyAction); root.brain.errands.take(root.brain.errands.local(d.urls)) }
    }
    Shortcut { sequence: "Escape"; enabled: root.writing; onActivated: root.brain.quietDown() }
}
