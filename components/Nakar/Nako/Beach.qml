import QtQuick

// Nako's beach: the background, what has been placed in the sand and, with `crab`, Nako wandering around. With `editable` items can be moved and removed.
// Idle, it costs nothing: the water only moves with `lively`.
Item {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    readonly property var treasures: brain.treasures
    property bool editable: false
    property bool crab: false
    property bool lively: false
    clip: true
    property real radius: 18
    readonly property bool still: brain.still || nakar.effort.resting
    readonly property bool pixel: brain.look === "pixel"
    readonly property bool night: brain.night
    readonly property real dry: .66                   // where the dry sand starts, from 0 to 1
    readonly property var scales: ({towel: 1.5, castle: 1.5, palm: 2.7, parasol: 2.0, lantern: .9, boat: 2.0, lighthouse: 2.8})
    function depth(y) { return .72 + .56 * (y - dry) / (1 - dry) }      // closer, bigger
    function side(id, y) { return Math.round(height * .20 * (scales[id] ?? .72) * depth(y)) }
    function clampY(y) { return Math.max(dry, Math.min(.97, y)) }
    // From a point in the scene to a spot in the sand
    function spot(px, py) { return {x: Math.max(.03, Math.min(.97, px / width)), y: clampY(py / height)} }
    function free() { return {x: .12 + Math.random() * .76, y: dry + .04 + Math.random() * (.90 - dry)} }
    function add(id, at) { const p = at ?? free(); treasures.place(id, p.x, p.y); if (crab) Qt.callLater(() => walker.visit(p.x, p.y)) }

    ShaderEffect {
        anchors.fill: parent; blending: true
        property real t: 0
        property real nightfall: root.night ? 1 : 0
        property real clouds: root.nakar.sky.present && !["clear", "lights"].includes(root.nakar.sky.now.sky) ? 1 : 0
        property real radio: root.radius
        property real grid: root.pixel ? 4 : 0
        property vector2d flank: Qt.vector2d(Math.max(1, width), Math.max(1, height))
        property real density: Screen.devicePixelRatio || 1
        vertexShader: Qt.resolvedUrl("crab.vert.qsb"); fragmentShader: Qt.resolvedUrl("beach.frag.qsb")
        // the sea, at twenty frames per second: no more is needed
        Timer { interval: 50; repeat: true; running: root.lively && root.visible && !root.still; onTriggered: parent.t += .05 }
    }
    MouseArea { anchors.fill: parent; enabled: root.crab; onClicked: m => { if (m.y / height > root.dry - .05) { const p = root.spot(m.x, m.y); walker.go(p.x, p.y) } } }

    component Shadow: Treasure { property real wide: 40; width: wide; height: Math.max(6, wide * .26); art: 40; night: root.night; pixel: root.pixel }
    Repeater {
        model: root.treasures.beach.length      // moving one does not rebuild all of them
        Item {
            id: thing
            required property int index
            readonly property var it: root.treasures.beach[index] ?? ({id: "seashell", x: 0, y: 1})
            property bool dragged: false
            property real px: it.x * root.width
            property real py: it.y * root.height
            readonly property real where: dragged ? root.clampY(py / root.height) : it.y
            readonly property real side: root.side(it.id, where)
            x: Math.round((dragged ? px : it.x * root.width) - side / 2); y: Math.round((dragged ? where * root.height : it.y * root.height) - side * .96)
            width: side; height: side; z: where * 100
            Shadow { wide: thing.side * .92; x: (parent.width - width) / 2 + wide * .06; y: parent.height * .955 - height / 2; visible: thing.it.id !== "towel" }
            Treasure { anchors.fill: parent; art: root.treasures.kind(thing.it.id)?.art ?? 1; tone: root.brain.tone; pixel: root.pixel; night: root.night; scale: thing.dragged ? 1.06 : 1; transformOrigin: Item.Bottom }
            MouseArea {
                anchors { fill: parent; margins: -2 }
                enabled: root.editable; acceptedButtons: Qt.LeftButton | Qt.RightButton
                cursorShape: thing.dragged ? Qt.ClosedHandCursor : Qt.OpenHandCursor; preventStealing: true
                property point grip
                onPressed: m => { grip = Qt.point(m.x - width / 2, m.y - height * .96) }
                onPositionChanged: m => { if (!(pressedButtons & Qt.LeftButton)) return; const p = mapToItem(root, m.x - grip.x, m.y - grip.y); thing.px = Math.max(8, Math.min(root.width - 8, p.x)); thing.py = p.y; thing.dragged = true }
                onReleased: m => { if (m.button === Qt.RightButton) return root.treasures.lift(thing.index); if (!thing.dragged) return; const p = root.spot(thing.px, thing.py); thing.dragged = false; root.treasures.shift(thing.index, p.x, p.y) }
            }
        }
    }

    // ── Nako, doing its own thing ──
    Item {
        id: walker
        visible: root.crab
        property real ax: .5
        property real ay: .84
        property real tx: ax
        property real ty: ay
        property var after: null
        readonly property real size: Math.round(root.height * .20 * root.depth(ay))
        readonly property bool walking: Math.abs(tx - ax) * root.width > 2 || Math.abs(ty - ay) * root.height > 2
        x: Math.round(ax * root.width - rig.width / 2); y: Math.round(ay * root.height - rig.height); z: ay * 100 + .5
        width: rig.width; height: rig.height
        function go(x, y, f) { after = f ?? null; rig.pace = 0; if (rig.gesture) rig.free(); if (root.still) { ax = tx = x; ay = ty = y; if (after) after(); return } tx = Math.max(.06, Math.min(.94, x)); ty = Math.max(root.dry + .02, Math.min(.95, y)); rig.facing = tx > ax ? 1 : -1; rig.pace = Math.abs(tx - ax) * root.width > 220 ? 2 : 1 }
        // Goes to look at something just placed, and stays beside it
        function visit(x, y) { const s = x > ax ? -1 : 1; go(x + s * size * .9 / root.width, y + .01, () => { rig.play("celebrate") }) }
        FrameAnimation {
            running: walker.walking && root.crab && root.visible
            onTriggered: {
                const dx = (walker.tx - walker.ax) * root.width, dy = (walker.ty - walker.ay) * root.height, d = Math.hypot(dx, dy), s = Math.min(d, rig.speed * 1.3 * Math.min(.034, frameTime))
                if (d < 2.5) { walker.ax = walker.tx; walker.ay = walker.ty; rig.pace = 0; const f = walker.after; walker.after = null; if (f) f(); return }
                walker.ax += dx / d * s / root.width; walker.ay += dy / d * s / root.height
            }
        }
        Timer {
            running: root.crab && root.visible && !root.still && !walker.walking; repeat: true; interval: 3600 + Math.random() * 3000
            onTriggered: {
                interval = 3600 + Math.random() * 4200
                if (rig.gesture && rig.gesture !== "breathe") return
                const d = Math.random(), b = root.treasures.beach
                if (b.length && d < .35) { const t = b[Math.floor(Math.random() * b.length)]; return walker.go(t.x + (t.x > .5 ? -1 : 1) * walker.size / root.width, t.y + .02, () => rig.play(["curious", "nod", "look"][Math.floor(Math.random() * 3)])) }
                if (d < .7) { const p = root.free(); return walker.go(p.x, p.y) }
                rig.play(["dance", "claw", "stretch", "somersault", "greet", "bubbles"][Math.floor(Math.random() * 6)])
            }
        }
        Nako {
            id: rig
            size: walker.size; look: root.brain.look; tone: root.brain.tone; shine: root.brain.shine; live: root.crab && root.visible; still: root.still; sandy: true
            wear: root.brain.wear.filter(w => kinds[w]?.[0] !== "hand")
        }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: { walker.tx = walker.ax; walker.ty = walker.ay; rig.pace = 0; rig.play(["laugh", "skip", "charm", "greet"][Math.floor(Math.random() * 4)]) } }
    }
}
