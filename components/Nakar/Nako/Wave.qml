import QtQuick

// A wave crossing from side to side. `start(1)` to the right, `start(-1)` to the left; emits `done` once it recedes.
Item {
    id: root
    property real tall: Math.max(150, Math.min(240, (Screen.height || 1080) * .20))
    property int dir: 1
    property real front: -1e6                 // where it is now, in pixels
    property real ebb: 1                      // how much water remains
    property bool going: false
    readonly property real speed: (width + tall * 2) / Math.max(3.4, Math.min(5.6, width / 400))
    signal done()
    function start(d) { dir = d; clock.t = 0; ebb = 1; front = d > 0 ? -tall * 1.2 : width + tall * 1.2; going = true }
    // How high the water rises at `x`. Same math as wave.frag
    function level(x) {
        const u = (front - x) * dir / tall; if (!going || u <= 0) return 0
        const s = Math.min(1, u / .6), k = (u - .7) / .95, h = s * s * (3 - 2 * s) * (.36 * Math.exp(-Math.max(u - .7, 0) / 4.5) + .64 * Math.exp(-k * k)) * ebb
        return tall * (h + .018 * Math.sin(x / tall * 5.1 - clock.t * 2.6) * Math.min(1, h * 3))
    }
    // Where the surface actually sits, with the crest leaning forward
    function surface(x) { let y = tall; for (let i = 0; i < 7; i++) y = level(x - dir * .40 * tall * Math.pow(Math.max(0, y) / tall, 2.2)); return y }
    FrameAnimation {
        id: clock
        property real t: 0
        running: root.going && root.visible
        onTriggered: {
            const dt = Math.min(.034, frameTime); t += dt; root.front += root.dir * root.speed * dt
            const past = (root.dir > 0 ? root.front - root.width : -root.front) / root.speed
            if (past > .2) { const q = Math.min(1, (past - .2) / 1.5); root.ebb = 1 - q * q * (3 - 2 * q); if (q >= 1) { root.going = false; root.done() } }
        }
    }
    ShaderEffect {
        visible: root.going
        width: root.width; height: Math.min(root.height, Math.ceil(root.tall * 1.75)); anchors.bottom: parent.bottom
        property real waveHeight: root.tall
        property real toward: root.dir
        property real forehead: root.front
        property real time: clock.t
        property real remains: root.ebb
        property vector2d measures: Qt.vector2d(width, height)
        vertexShader: "crab.vert.qsb"
        fragmentShader: "wave.frag.qsb"
    }
}
