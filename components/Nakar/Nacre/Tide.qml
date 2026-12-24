import QtQuick
import Quickshell
import Nakar.Parts

// Tide: water colored from an image that rises with `level` (0 to 1) and moves while `running`,
// when being viewed: in another window it stays still and uses no resources.
Item {
    id: tide
    property string source: ""           // colors come from here
    property string seed: ""             // or from this name, if there is no image
    property real level: 0
    property bool running: false
    property real force: Theme.dark ? 0.5 : 0.46
    readonly property var tones: { let h = 7; for (let i = 0; i < seed.length; i++) h = (h * 31 + seed.charCodeAt(i)) >>> 0; const all = ["#ff9d7a", "#4cc3bd", "#b7a4f5", "#f2c078", "#7fb4e8", "#f093b0"]; return [all[h % 6], all[(h >>> 5) % 6], all[(h >>> 9) % 6]]; }
    // the liveliest colors in the image; grays do not tint
    readonly property var colors: {
        const l = [];
        if (source) for (const c of quant.colors) l.push(c);
        const vivid = l.filter(c => c.hslSaturation > 0.16 && c.hslLightness > 0.12 && c.hslLightness < 0.94).sort((a, b) => b.hslSaturation - a.hslSaturation);
        const pick = vivid.length ? vivid : l.length ? l : tones.map(t => Qt.color(t));
        return [0, 1, 2].map(i => tune(pick[Math.min(pick.length - 1, i * Math.max(1, Math.floor(pick.length / 3)))]));
    }
    function tune(c) { return Theme.dark ? Qt.hsla(Math.max(0, c.hslHue), Math.min(0.7, c.hslSaturation), 0.36, 1) : Qt.hsla(Math.max(0, c.hslHue), Math.min(0.85, c.hslSaturation), 0.7, 1); }
    ColorQuantizer { id: quant; source: tide.source; depth: 3; rescaleSize: 48 }
    property real clock: 0
    Timer { interval: 66; repeat: true; running: tide.running && tide.visible && tide.Window.active && !Theme.plain; onTriggered: tide.clock += 0.066 }
    property color a: colors[0]
    property color b: colors[1]
    property color c: colors[2]
    Behavior on a { ColorAnimation { duration: 700 } }
    Behavior on b { ColorAnimation { duration: 700 } }
    Behavior on c { ColorAnimation { duration: 700 } }
    property real shown: 0.04 + 0.9 * Math.max(0, Math.min(1, level))
    Behavior on shown { id: rise; enabled: !Theme.plain && tide.visible && Math.abs((rise.targetValue ?? 0) - tide.shown) > 0.03; NumberAnimation { duration: 600; easing.type: Easing.OutCubic } }
    Rectangle { visible: Theme.plain; width: parent.width; height: parent.height * tide.shown; y: parent.height - height; color: Theme.fade(tide.b, tide.force) }
    ShaderEffect {
        visible: !Theme.plain
        anchors.fill: parent
        function v(c) { return Qt.vector4d(c.r, c.g, c.b, 1); }
        property real waterLevel: tide.shown
        property real time: tide.clock
        property real strength: tide.force
        property vector2d zone: Qt.vector2d(width, height)
        property vector4d one: v(tide.a)
        property vector4d two: v(tide.b)
        property vector4d three: v(tide.c)
        fragmentShader: Qt.resolvedUrl("shaders/tide.frag.qsb")
    }
}
