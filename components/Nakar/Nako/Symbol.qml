import QtQuick

// The symbol that pops up beside Nako's head. Shows what it feels at a glance: jumps in, plays out, and leaves. One at a time.
//   exclama   startled or alert       pregunta  doubt or question        idea      had an idea             corazon  affection
//   nota      music playing           gota      awkward / nervous        enfado    got angry               puntos   thinking (stays until `stop`)
//   chispas   celebrating             zeta      sleeping                 estrellas dizzy                   nube     sad
//   hecho     done                    no        nope                     risa      cracking up
//   pompas    blowing bubbles         perla     found a treasure
Item {
    id: root
    property real k: .6                      // pixels per drawing unit
    property color tone: "#ff6b4a"
    property bool pixel: false
    property bool still: false               // no motion: appears, reads, and fades
    property int side: 1
    readonly property var kinds: ({exclaim: [1, 1.5], question: [2, 2.1], idea: [3, 2.1], heart: [4, 2.0], note: [5, 2.5], drop: [6, 1.8], anger: [7, 1.7], dots: [8, 2.4], sparks: [9, 1.9], zzz: [10, 2.8],
        stars: [11, 2.8], cloud: [12, 2.8], done: [13, 1.4], no: [14, 1.3], laughter: [15, 1.5], bubbles: [16, 2.6], pearl: [17, 2.6]})
    property string kind: ""
    property string last: ""                 // the last one, for tests
    property double since: 0
    property bool holds: false               // stays until told otherwise
    readonly property bool shown: kind !== ""

    function show(id, stays) {
        if (!kinds[id]) return
        if (kind === id && holds && stays) return
        kind = last = id; holds = stays === true; since = Date.now(); clock.t = 0; clock.end = holds ? 1e9 : kinds[id][1]
        side = 1; pen.set()
    }
    function stop(id) { if (kind && holds && (!id || id === kind)) { holds = false; clock.end = Math.min(clock.end, clock.t + .22) } }
    function clear() { kind = ""; holds = false }

    FrameAnimation {
        id: clock
        property real t: 0
        property real end: 0
        property real frame: 1
        running: root.shown && root.visible && !root.still
        onTriggered: {
            const dt = Math.min(.04, frameTime)
            t += dt; frame += dt
            if (t >= end) return root.clear()
            if (root.pixel && frame < .083) return
            frame = 0; pen.set()
        }
    }
    Timer { interval: root.shown ? root.kinds[root.kind][1] * 1000 : 1000; running: root.shown && root.still && !root.holds; onTriggered: root.clear() }

    ShaderEffect {
        id: pen
        readonly property rect area: Qt.rect(-84, -66, 168, 104)
        visible: root.shown
        x: Math.round(area.x * root.k); y: Math.round(area.y * root.k); width: Math.ceil(area.width * root.k); height: Math.ceil(area.height * root.k)
        function set() {
            const t = root.still ? .62 : clock.t, left = clock.end - clock.t
            const pop = t >= .42 ? 1 : 1 + Math.pow(2, -9 * t / .42) * Math.sin((t / .42 * 7 - .75) * 2.094), out = root.still ? 1 : Math.max(0, Math.min(1, left / .2))
            life = Qt.vector4d(t, Math.max(0, pop) * (.6 + .4 * out), out, root.side)
        }
        property real stride: area.width / Math.max(1, width) / (Screen.devicePixelRatio || 1)
        property real grid: root.pixel ? Math.max(1, Math.round(root.k * 100 / 34)) * area.width / Math.max(1, width) : 0
        property real glyphKind: root.shown ? root.kinds[root.kind][0] : 0
        property vector4d zone: Qt.vector4d(area.x, area.y, width / root.k, height / root.k)
        property vector4d life: Qt.vector4d(0, 0, 0, 1)
        property vector4d shade: Qt.vector4d(root.tone.r, root.tone.g, root.tone.b, 1)
        vertexShader: "crab.vert.qsb"
        fragmentShader: "symbol.frag.qsb"
    }
}
