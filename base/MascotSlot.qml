// Nako's body on the desktop: walks along the floor left free by the dock and bar, burrows into the sand and pops out elsewhere, falls with
// an umbrella, rises with a balloon, and can be dragged. The window is only as big as needed: a strip at the bottom, and full height while falling, rising, peeking, or being held.
// Not full height always: while talking the clickable area changes, which interrupts dragging underneath.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Nako

PanelWindow {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    readonly property int size: brain.size
    color: "transparent"
    exclusiveZone: 0
    anchors { left: true; right: true; bottom: true }
    // Resizing while visible causes a jump: that is why the wave fits inside the strip
    readonly property int strip: size + 360
    readonly property bool tall: mode === "fall" && !soaked || mode === "rise" || mode === "drag" || mode === "spy" || h > strip - size * 2.6
    implicitHeight: tall ? (screen?.height ?? 1080) : strip
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "dock"           // KWin slides and fades the ones it does not know, and it was seen twice when it got home: this one moves by itself
    // The keys go to it when it is called, also with a shortcut; from then on, a click somewhere else takes them away
    WlrLayershell.keyboardFocus: !(brain.field || brain.attended) ? WlrKeyboardFocus.None : takes.running ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.OnDemand
    Timer { id: takes; interval: 700; running: root.brain.field || root.brain.attended }
    // The mask only tracks the item's own position, not its parent's: that is why `solid` hangs off the window
    mask: Region { item: solid; Region { item: bubble.visible ? bubble : null } }
    // The keys went to another window: whoever was talking to it has moved on
    Item {
        readonly property bool attentive: Window.active
        onAttentiveChanged: if (!attentive && root.brain.attended) elsewhere.restart(); else elsewhere.stop()
        Timer { id: elsewhere; interval: 160; onTriggered: if (!parent.attentive) root.brain.leftAlone() }
    }
    Item { id: solid; x: spot.x - 4; y: spot.y - 4; width: root.mode === "rise" ? 0 : spot.width + 8; height: spot.height + 4 }

    // ── where it is: px is Nako's center and h is the distance from the floor to its feet ──
    property real px: -1000
    property real h: 0
    property real vx: 0
    property real vh: 0
    property string mode: ""                 // "", walk, fall, rise, drag, dig (entering or leaving the sand), tunnel (underneath), surf (riding the wave), spy (peeking behind a window)
    property real goal: 0
    property var done: null
    property real ceiling: 0
    readonly property bool landed: mode !== "fall" && mode !== "rise" && mode !== "drag" && mode !== "dig" && mode !== "tunnel" && mode !== "surf" && mode !== "spy" && px > 0
    readonly property bool busy: mode !== "" || rig.gesture !== "" && ["look", "antenna", "claw", "breathe"].indexOf(rig.gesture) < 0
    function clampX(x) { return Math.max(size * .7, Math.min(width - size * .7, x)) }
    function finish() { mode = ""; rig.pace = 0; const f = done; done = null; if (f) f() }

    function act(gesture) { if (["castle", "bury", "fish", "launch"].includes(gesture)) rig.castleSide = px > width - size * 2 ? -1 : 1; rig.play(gesture); return rig.lasts }
    function sign(id) { rig.sign(id) }
    readonly property string gesture: rig.gesture
    readonly property bool drawn: rig.bare
    readonly property bool surfing: rig.surfing
    // Burrows into the sand and stays inside
    function sink(f) { done = f; rig.tunnel = 0; rig.haste = 1.25; under = true; mode = "dig"; rig.play("sink"); brain.cue("sinks") }
    property bool under: false
    function stress(mark) { rig.stress(mark) }
    readonly property string symbol: rig.symbol || rig.lastSymbol
    function focusField() { bubble.focusField() }
    function walkTo(x, f, quick) {
        if (!landed) return
        goal = x; done = f ?? null
        if (brain.still) { px = x; return finish() }
        if (Math.abs(goal - px) < 8) return finish()
        rig.facing = goal > px ? 1 : -1; rig.pace = quick || Math.abs(goal - px) > 420 ? 2 : 1; mode = "walk"
    }
    function somewhere() { const x = clampX(Math.random() * width); return Math.abs(x - px) < 160 ? clampX(px + (px > width / 2 ? -1 : 1) * (200 + Math.random() * 300)) : x }
    // Nearby, walking. Far away, sometimes under the sand, unless its theme would rather see it run (`without: ["burrow"]`)
    function wander(f) { const x = somewhere(); if (!brain.still && Math.abs(x - px) > 360 && Math.random() < .5 && !(brain.own.without ?? []).includes("burrow")) burrow(x, f); else walkTo(x, f) }
    // Burrows in, the mound travels, and it pops out there. If the path is long, halfway through it pokes its eyes out to see where it is going
    property bool peeked: false
    function burrow(x, f) {
        if (!landed || brain.still) return walkTo(x, f)
        goal = clampX(x); done = f ?? null; peeked = Math.abs(goal - px) < 520
        rig.facing = goal > px ? 1 : -1; rig.haste = 1.15; mode = "dig"; rig.tunnel = rig.facing; rig.play("sink"); brain.cue("sinks")
    }
    function surface() { rig.tunnel = 0; mode = "dig"; rig.play("emerge"); brain.cue("sprouts") }
    // A treasure that was under the sand
    function treasure(f) { burrow(somewhere(), () => { rig.sign("pearl"); rig.play("celebrate"); if (f) f() }) }
    // ── the wave: comes from behind, lifts it onto the board, and drops it on the other side ──
    // Distance from the screen edge to the floor it walks on: the dock, if at the bottom
    readonly property int floorUp: { const d = nakar.tour.slots.dock; return d && d.visible && d.effectiveEdge === "bottom" && !d.autoHide ? d.effectiveSize : 0 }
    property real shore: 0
    function awaitWave(dir, f) { back(); rig.free(); rig.pace = 0; holding = ""; done = f ?? null; shore = dir > 0 ? width - Math.max(size * 3.4, width * .15) : Math.max(size * 3.4, width * .15); rig.facing = dir; mode = "surf" }
    // ── behind a window: the top edge hides its body ──
    property real ledge: 0                   // how high above the floor that edge is
    property real peep: 0                    // how far it peeks out, from 0 to 1
    Behavior on peep { enabled: root.mode === "spy"; NumberAnimation { duration: 420; easing.type: root.peep > .1 ? Easing.InBack : Easing.OutBack } }
    readonly property bool spying: mode === "spy"
    function spy(x, up, f) { rig.free(); rig.pace = 0; rig.haste = 1; holding = ""; done = f ?? null; peep = 0; px = clampX(x); ledge = up - floorUp; h = 0; mode = "spy"; Qt.callLater(() => { peep = 1 }) }
    function duck() { if (spying) { peep = 0; ducked.restart() } }
    Timer { id: ducked; interval: 460; onTriggered: { if (!root.spying) return; const f = root.done; root.done = null; if (f) f(); else root.unspy() } }
    // Returns to the floor through the sand
    function unspy() { peep = 0; h = 0; rig.buried = true; surface() }
    function dug(g) {
        if (g === "peek" && mode === "tunnel") return
        if (mode !== "dig") return
        if (g === "emerge") { rig.haste = 1; return finish() }
        if (g !== "sink") return
        if (under) { under = false; rig.haste = 1; const f = done; done = null; return f() }
        if (rig.tunnel) { mode = "tunnel"; return }
        if (going && done) return finish()
        surface()
    }
    function toCenter() { walkTo(width / 2) }
    // Peeks out from below, half-hidden
    property bool peeking: false
    function peek() { peeking = true; px = clampX(Math.random() * width); vh = 0; h = -size * .52; mode = "" }
    function back() { if (!peeking) return; peeking = false; h = 0; rig.bump(5) }
    // Goes on a trip off the edge and comes back later
    function trip(f) { const side = px > width / 2 ? 1 : -1; walkTo(side > 0 ? width + size : -size, () => { brain.after(9000, () => { root.walkTo(root.clampX(side > 0 ? root.width - 260 : 260), f) }) }) }
    function floatAbout() { rise(Math.min(260, height * .4), () => { root.drop(true) }) }
    function rise(to, f) { ceiling = to; done = f; brain.prop_ = ""; holding = "globe"; vh = 0; mode = "rise" }
    function drop(soft) { holding = soft ? "umbrella" : ""; vh = 0; rig.facing = vx < 0 ? -1 : 1; mode = "fall" }
    // Was leaving and got called: stays
    property bool going: false
    function stay() {
        back()
        if (!going) return
        going = false; done = null; brain.sandy = false
        if (mode === "dig" || mode === "tunnel") return         // comes out as soon as it finishes burrowing in
        if (mode === "rise") drop(false); else if (mode === "walk") walkTo(clampX(px), null, true)
    }
    function leave(f) {
        going = true
        if (mode === "spy") { brain.sandy = brain.nest !== null; peep = 0; done = f; return ducked.restart() }
        if (mode === "surf") mode = ""
        if (brain.still || !brain.nest) { if (brain.still) return f(); return walkTo(px > width / 2 ? width + size : -size, f) }
        back()
        // Almost always through the sand: burrows here and pops out in its bar corner
        if (mode === "dig" || mode === "tunnel" || landed && h <= 0 && Math.random() < .7) {
            brain.sandy = true; done = f
            if (mode === "tunnel" || rig.buried) { rig.tunnel = 0; return finish() }
            rig.tunnel = 0; rig.haste = 1.2; mode = "dig"
            if (rig.gesture !== "sink") { rig.play("sink"); brain.cue("sinks") }
            return
        }
        // Its home is on the desktop itself, not in the bar: it walks up to it
        const feet = brain.nest.feet
        if (feet !== undefined && landed && h <= 0) return walkTo(nestX(), () => { if (feet > 60) root.rise(feet - floorUp, f); else f() }, true)
        const up = () => root.rise(4000, f)
        const x = nestX()
        if (landed && Math.abs(x - px) > 60) walkTo(x, up, true); else up()
    }
    property string holding: ""
    function nestX() { const n = brain.nest; return n ? clampX(n.mapToItem(null, n.width / 2, 0).x) : clampX(width * .78) }
    function arrive() {
        const how = brain.arrival
        if (how === "side" || brain.still) { px = clampX(nestX()); h = 0; return }
        px = nestX(); vx = 0
        // Comes to peek behind a window without touching the floor
        if (how === "spies") { h = 0; mode = "dig"; rig.buried = true; return hiding.start() }
        const feet = brain.nest?.feet
        if (feet !== undefined && how !== "sand") { h = Math.max(0, feet - floorUp); if (h > 4) return drop(how === "umbrella"); h = 0; rig.facing = px > width / 2 ? -1 : 1; return Qt.callLater(finish) }
        // In the bar it is burrowing in: appears here once it is no longer visible there
        if (how === "sand") { h = 0; px = clampX(px + (Math.random() - .5) * Math.min(520, width * .4)); rig.buried = true; rig.haste = 1.15; mode = "dig"; return emerging.start() }
        h = height - size * .4
        drop(how === "umbrella")
        rig.facing = Math.random() < .5 ? 1 : -1
    }
    Timer { id: emerging; interval: root.brain.nest ? 1150 : 200; onTriggered: if (root.mode === "dig") root.surface() }
    Timer { id: hiding; interval: root.brain.nest ? 1300 : 200; onTriggered: if (root.mode === "dig" && !root.brain.lookOver()) root.surface() }
    // Waits for the window to have its size
    property bool arrived: false
    function settle() { if (!arrived && width > 200 && height > (["side", "sand", "spies"].includes(brain.arrival) ? 100 : strip + 20)) { arrived = true; arrive() } }
    onWidthChanged: { settle(); if (arrived && landed && !brain.game && mode === "") px = clampX(px) }
    onHeightChanged: settle()
    Component.onCompleted: { brain.body = root; if (["sand", "spies"].includes(brain.arrival)) mode = "dig"; else if (brain.arrival !== "side") mode = "fall"; settle() }
    Component.onDestruction: if (brain.body === root) brain.body = null

    FrameAnimation {
        running: root.arrived && !["", "drag", "dig", "spy"].includes(root.mode)
        property real t: 0
        onRunningChanged: t = 0
        onTriggered: {
            const dt = Math.min(.033, frameTime)
            t += dt
            if (root.mode === "walk") {
                const dir = root.goal > root.px ? 1 : -1, left = Math.abs(root.goal - root.px)
                if (rig.pace > 1 && left < 60) rig.pace = 1
                root.px += dir * Math.min(left, rig.speed * dt * Math.min(1, t * 3))
                if (left < 2) root.finish()
            } else if (root.mode === "tunnel") {
                if (rig.digging) return
                const dir = root.goal > root.px ? 1 : -1, left = Math.abs(root.goal - root.px)
                if (!root.peeked && t > .9) { root.peeked = true; return rig.play("peek") }
                root.px += dir * Math.min(left, root.size * 4.2 * dt * Math.min(1, t * 2.5))
                if (t % .22 < dt) rig.fling(.16, -dir)
                if (left < 2) root.surface()
            } else if (root.mode === "surf") {
                const sea = root.brain.sea, dir = rig.facing
                if (!sea?.rolling) { if (t > 6 || sea === null && t > 2) { rig.surfing = false; root.drop(false) } return }
                const seat = sea.front - dir * sea.tall * .36            // on top, just behind the foam
                if (!rig.surfing) { if ((seat - root.px) * dir < 0) return; rig.surfing = true; rig.sign("sparks") }
                root.px += (seat - root.px) * Math.min(1, dt * 14)
                const up = Math.max(0, sea.surface(root.px) - root.floorUp + root.size * .02)
                root.h += (up - root.h) * Math.min(1, dt * 12)
                if ((root.px - root.shore) * dir >= 0) { rig.surfing = false; root.vx = dir * 170; root.vh = 240; root.soaked = true; root.mode = "fall" }
            } else if (root.mode === "fall") {
                const soft = root.holding === "umbrella"
                root.vh -= 2300 * dt * (soft ? .3 : 1)
                if (soft) { root.vh = Math.max(-170, root.vh); root.px = root.clampX(root.px + Math.sin(t * 2.1) * 46 * dt) } else root.px = root.clampX(root.px + root.vx * dt)
                root.vx *= Math.pow(.2, dt)
                root.h += root.vh * dt
                if (root.h <= 0) {
                    const hit = -root.vh
                    root.h = 0
                    if (hit > 500 && !soft) { root.vh = hit * .22; rig.bump(7) }         // a small hop
                    else { root.vh = 0; root.vx = 0; root.holding = ""; rig.bump(soft ? 2.5 : 5); if (!root.brain.still) rig.fling(soft ? .25 : .55, 0, root.soaked); root.finish(); if (root.soaked) { root.soaked = false; rig.play("soaked") } }
                }
            } else if (root.mode === "rise") {
                root.vh = Math.min(300, root.vh + 420 * dt)
                root.px += Math.sin(t * 2.4) * 26 * dt
                root.h += root.vh * dt
                if (root.h >= root.ceiling || root.h > root.height) root.finish()
            }
        }
    }

    // Dropped from high up or in the bar
    property bool soaked: false
    property double grabbed: 0
    readonly property int ground: 5           // how much floor is visible under its feet
    Item {
        id: stage
        width: root.width; height: root.spying ? root.height - root.ledge : root.height; clip: root.spying
    Item {
        id: spot
        width: rig.width; height: rig.height
        x: Math.round(root.px - width / 2); y: root.spying ? Math.round(stage.height - height * (root.peep * .72 - .06)) : Math.round(root.height - root.h - height - root.ground)
        visible: root.arrived
        Body {
            id: rig
            nakar: root.nakar; held: root.mode === "drag"
            size: root.size
            look: root.brain.look; tone: root.brain.tone; shine: root.brain.shine; working: root.brain.working
            wear: root.holding ? [root.holding].concat(root.brain.wear) : root.brain.wear
            mood: root.mode === "drag" ? "surprise" : root.brain.mood
            still: root.brain.still; resting: root.nakar.effort.resting; sandy: root.h <= 0 && !root.peeking && !root.spying; shadow: !root.spying
            lounging: root.brain.lounging && root.mode === ""; parasol: sandy && root.mode === "" && (lounging || root.brain.asleep && !root.brain.night && !root.brain.weatherwear.includes("umbrella"))
            catching: root.brain.catching; catchIcon: root.brain.catchIcon
            onDone: g => root.dug(g)
            talking: root.brain.voice.speaking || bubble.typing; mouthOpen: root.brain.voice.speaking ? root.brain.voice.mouth : -1
            live: root.visible; aloft: root.h > 4
            gaze: touch.containsMouse ? Qt.point(Math.max(-1, Math.min(1, (touch.mouseX - width / 2) / 34)), Math.max(-1, Math.min(1, (touch.mouseY - height * .3) / 30))) : bubble.visible ? Qt.point(.2, -.7) : Qt.point(0, 0)
        }
        DropArea {
            anchors { fill: parent; margins: -4 } keys: ["text/uri-list"]
            onEntered: d => { d.accept(Qt.CopyAction); root.brain.errands.near(true) }
            onExited: root.brain.errands.near(false)
            onDropped: d => { d.accept(Qt.CopyAction); root.brain.errands.take(root.brain.errands.local(d.urls)) }
        }
        MouseArea {
            id: touch
            // small, but easy to grab
            anchors { fill: parent; margins: -4 }
            hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton
            cursorShape: root.mode === "drag" ? Qt.ClosedHandCursor : Qt.PointingHandCursor
            property point from
            property point was
            property real rubbed: 0
            property double moved: 0
            property double rubStart: 0
            property int turns: 0
            property int way: 0
            onPressed: m => { from = Qt.point(m.x, m.y) }
            onPositionChanged: m => {
                if (pressedButtons & Qt.LeftButton) {
                    if (root.mode !== "drag") {
                        if (Math.hypot(m.x - from.x, m.y - from.y) < 9) return
                        root.back(); root.done = null; root.peep = 0; rig.surfing = false; rig.pace = 0; rig.free(); root.going = false; root.holding = ""; root.mode = "drag"; root.brain.quietDown(); root.brain.touch(); root.brain.called = true; root.grabbed = Date.now(); rig.play("scare")
                    }
                    const p = mapToItem(root.contentItem, m.x, m.y), x = root.clampX(p.x), up = Math.max(0, root.height - p.y - root.size * .55)
                    root.vx = (x - root.px) * 14; moved = Date.now(); root.px = x; root.h = Math.min(root.height - root.size * .8, up)
                    rig.sway(root.vx)
                    return
                }
                // petting: moving back and forth over it without clicking
                const dir = Math.sign(m.x - was.x), now = Date.now()
                if (now - rubStart > 2200) { rubStart = now; turns = 0 }
                if (dir && dir !== way) { way = dir; turns++ }
                was = Qt.point(m.x, m.y)
                if (turns >= 6 && !rig.gesture) { turns = 0; root.brain.petted() }
            }
            onReleased: m => {
                if (root.mode === "drag") {
                    const n = root.brain.nest
                    if (n && root.h > root.height - 130 && Math.abs(root.px - root.nestX()) < 130) { root.mode = ""; return root.brain.home() }
                    const high = root.h > 260, long = Date.now() - root.grabbed > 5000
                    // Thrown if released while moving; if the hand had stopped, it falls right there
                    root.vx = Date.now() - moved > 90 ? 0 : Math.max(-900, Math.min(900, root.vx)); root.drop(false)
                    if (high || long) root.done = () => root.brain.say(root.brain.line(long ? "tired" : "loose"))
                } else if (m.button === Qt.RightButton) root.brain.menu(); else if (root.brain.speech || root.brain.field) { rig.push((width / 2 - m.x) / width * 1.6, .5); root.brain.poked() } else root.brain.tapped()
            }
        }
    }

    }
    MascotBubble {
        id: bubble
        nakar: root.nakar
        visible: (root.landed && root.mode === "" || root.spying && root.peep > .9) && !root.peeking && (root.brain.speech !== null || root.brain.field || root.brain.voice.listening)
        readonly property real head: root.px
        x: Math.round(Math.max(12, Math.min(root.width - width - 12, head - width / 2)))
        y: Math.round(spot.y - height - root.size * .34)        // with room for the symbol
        tail: head - x
    }
    Shortcut { sequence: "Escape"; enabled: root.brain.field; onActivated: root.brain.quietDown() }
}
