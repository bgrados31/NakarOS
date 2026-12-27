// The pearl and the water around it. Each step says where it goes and what it becomes, and it gets there on its own.
// It costs nothing at rest: a while after the last movement the water stops, and it is only drawn again when something changes.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: scene
    // ── what it is ──
    property real cx: width / 2
    property real cy: height / 2
    property real r: 100
    property real land: 0
    property real split: 0
    property real cut: 0.5
    property real ring: 0
    property real joined: 0
    property real scan: 0
    property real grow: 0
    property real level: 0
    property real swell: 1
    property real dim: 0
    property real arc: 0
    property real amount: 0
    property real tinted: 0
    property color tint: Ink.red
    property bool held: false            // the finger moves it: no delay
    property bool busy: false            // something is happening: the water does not stop
    // ── the globe ──
    property point spin: Qt.point(0, 0)
    property point pin: Qt.point(0, 0)
    property int zone: 0
    property real since: 9
    function ripple() { if (Theme.plain) return; wave.restart(); wake(); }
    NumberAnimation { id: wave; target: scene; property: "since"; from: 0; to: 5; duration: 5000 }
    // ── a touch on its surface ──
    property vector4d touch: Qt.vector4d(0, 0, 9, 0)
    function poke(x, y) { if (Theme.plain) return; touch = Qt.vector4d(x, y, 0, 0); wake(); }
    property point pointer: Qt.point(0, 0)

    // ── time ──
    property real time: 8
    property int spare: 0                // frames until it rests
    function wake() { spare = 360; }
    onSpareChanged: if (spare > 0 && !beat.running && !Theme.plain) beat.start()
    onBusyChanged: if (busy) wake()
    Timer {
        id: beat
        // Thirty a second is enough for water, and leaves the rest for the installation
        interval: 33; repeat: true; running: false
        onTriggered: {
            const calm = Math.min(1, scene.spare / 60);       // it does not stop dead: it slows down
            scene.time += 0.033 * calm;
            if (scene.touch.z < 4) scene.touch = Qt.vector4d(scene.touch.x, scene.touch.y, scene.touch.z + 0.033, 0);
            if (!scene.busy && --scene.spare <= 0 || !scene.visible) stop();
        }
    }
    Component.onCompleted: wake()

    component Glide: NumberAnimation { duration: 900; easing.type: Easing.OutCubic }
    readonly property bool glides: !Theme.plain && !held
    Behavior on cx { enabled: scene.glides && !resize.running; Glide {} }
    Behavior on cy { enabled: scene.glides && !resize.running; Glide {} }
    Behavior on r { enabled: scene.glides && !resize.running; Glide { duration: 800 } }
    Behavior on land { enabled: scene.glides; Glide {} }
    Behavior on split { enabled: scene.glides; Glide {} }
    Behavior on cut { enabled: scene.glides; Glide { duration: 600 } }
    Behavior on ring { enabled: scene.glides; Glide {} }
    Behavior on joined { enabled: scene.glides; Glide {} }
    Behavior on scan { enabled: scene.glides; Glide { duration: 500 } }
    Behavior on grow { enabled: scene.glides; Glide {} }
    Behavior on level { enabled: scene.glides; Glide { duration: 1400 } }
    Behavior on dim { enabled: scene.glides; Glide {} }
    Behavior on arc { enabled: scene.glides; Glide {} }
    Behavior on amount { enabled: scene.glides; Glide { duration: 420 } }
    Behavior on tinted { enabled: scene.glides; Glide {} }
    Behavior on tint { enabled: scene.glides; ColorAnimation { duration: 420 } }
    // When the window changes size there is nothing to travel to
    Timer { id: resize; interval: 120 }
    onWidthChanged: resize.restart()
    onHeightChanged: resize.restart()

    Image { id: map; visible: false; source: "../map/world.png"; smooth: false; mipmap: false }
    ShaderEffect {
        anchors.fill: parent
        visible: map.status === Image.Ready
        blending: false
        // Kept as a picture: what moves on top does not make it be drawn again
        layer.enabled: true
        property var world: map
        property real time: scene.time
        property real radius: Math.max(1, scene.r)
        property real land: scene.land
        property real split: scene.split
        property real cut: scene.cut
        property real ring: scene.ring
        property real joined: scene.joined
        property real scan: scene.scan
        property real grow: scene.grow
        property real level: scene.level
        property real swell: scene.swell
        property real dim: scene.dim
        property real arc: scene.arc
        property real amount: scene.amount
        property real tinted: scene.tinted
        property real zone: scene.zone
        property real since: scene.since
        property vector2d extent: Qt.vector2d(width, height)
        property vector2d center: Qt.vector2d(scene.cx, scene.cy)
        property vector2d spin: Qt.vector2d(scene.spin.x, scene.spin.y)
        property vector2d pin: Qt.vector2d(scene.pin.x, scene.pin.y)
        property vector2d pointer: Qt.vector2d(scene.pointer.x, scene.pointer.y)
        property vector4d touch: scene.touch
        property vector4d tint: Qt.vector4d(scene.tint.r, scene.tint.g, scene.tint.b, 1)
        fragmentShader: Qt.resolvedUrl("../pearl/pearl.frag.qsb")
    }
}
