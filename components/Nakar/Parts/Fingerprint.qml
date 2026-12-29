import QtQuick
import QtQuick.Shapes

// A fingerprint inside a drop of nacre glass that lights up from its core as it is read: `progress`, from 0 to 1. `beat()`, a finger touched the reader;
// `wrong`, it was not known. It follows the pointer, and at rest nothing is drawn again.
Item {
    id: mark
    property real size: 96
    property real progress: 0
    property bool wrong: false
    property color ink: Theme.cream
    property color lit: wrong ? Theme.danger : Theme.accentText
    property real rest: .3      // how much the ridges not yet known are seen
    width: size; height: size
    function beat() { if (!Theme.plain) { pulse.restart(); wave.restart() } }
    onWrongChanged: if (wrong && !Theme.plain) no.restart()
    component Ridges: Shape {
        id: ridges
        property color tone
        width: 24; height: 24; preferredRendererType: Shape.CurveRenderer
        transform: Scale { xScale: mark.size / 24; yScale: mark.size / 24 }
        ShapePath {
            fillColor: "transparent"; strokeColor: ridges.tone; strokeWidth: 1.25; capStyle: ShapePath.RoundCap; joinStyle: ShapePath.RoundJoin
            PathSvg { path: "M4.2 8.6C5.400 4.700 8.400 2.400 12 2.400c4.500 0 8 3.500 8 8.100 0 1.300 0 2.500-.1 3.700 M3.700 12.300c.1 1.400 0 2.700-.3 4 M6.100 18.900c.6-2.200.6-5 .6-8.400A5.300 5.300 0 0 1 12 5.100c3 0 5.300 2.400 5.300 5.400 0 3-.1 5.900-.7 8.700 M9 20.700c.6-2.900.5-6.400.5-10.200A2.550 2.550 0 0 1 12 7.900c1.400 0 2.500 1.100 2.500 2.600 0 3.900 0 7.400-.9 10.900 M12 10.700c.1 3.900 0 7.300-.7 10.900 M19.500 16.800c-.1.9-.2 1.700-.4 2.500" }
        }
    }
    Item {
        id: hand
        width: mark.size; height: mark.size
        HoverHandler { id: pointer; enabled: !Theme.plain }
        ShaderEffect {
            id: glass
            anchors.fill: parent; visible: !lines.visible; fragmentShader: "print.frag.qsb"
            property real side: width * Screen.devicePixelRatio
            property real dark: Theme.dark ? 1 : 0
            property real much: mark.wrong ? 1 : mark.progress
            property real rest: mark.rest
            property real gone: 0
            property real sweep: 0
            property real wrong: mark.wrong ? 1 : 0
            property real lit: pointer.hovered ? 1 : 0
            property point light: Qt.point(pointer.point.position.x / width, pointer.point.position.y / height)
            property color ink: mark.ink
            property color own: Theme.accentText
            property color bad: Theme.danger
            Behavior on much { enabled: !Theme.plain; NumberAnimation { duration: 380; easing.type: Easing.OutCubic } }
            Behavior on wrong { enabled: !Theme.plain; NumberAnimation { duration: 180 } }
            Behavior on lit { NumberAnimation { duration: 220 } }
            onVisibleChanged: if (visible && !Theme.plain) greets.restart()
            Component.onCompleted: if (visible && !Theme.plain) greets.restart()
            NumberAnimation { id: greets; target: glass; property: "sweep"; from: 0; to: 1; duration: 1500; easing.type: Easing.InOutSine }
            NumberAnimation { id: wave; target: glass; property: "gone"; from: 0; to: 1; duration: 700; easing.type: Easing.OutCubic; onStopped: glass.gone = 0 }
        }
        // Without a graphics card to draw it, the lines alone
        Item {
            id: lines
            anchors.fill: parent; visible: GraphicsInfo.api === GraphicsInfo.Software || glass.status === ShaderEffect.Error
            Ridges { tone: Qt.alpha(mark.ink, .2) }
            Item {
                id: full
                property real level: mark.wrong ? 1 : mark.progress
                Behavior on level { enabled: !Theme.plain; NumberAnimation { duration: 380; easing.type: Easing.OutCubic } }
                y: mark.size * (1 - level); width: mark.size; height: mark.size - y; clip: true
                Ridges { y: -full.y; tone: mark.lit }
            }
        }
    }
    SequentialAnimation {
        id: pulse
        NumberAnimation { target: hand; property: "scale"; to: .94; duration: 90 }
        NumberAnimation { target: hand; property: "scale"; to: 1; duration: 240; easing.type: Easing.OutBack }
    }
    SequentialAnimation {
        id: no
        NumberAnimation { target: hand; property: "x"; to: -6; duration: 60 }
        NumberAnimation { target: hand; property: "x"; to: 6; duration: 90 }
        NumberAnimation { target: hand; property: "x"; to: -4; duration: 80 }
        NumberAnimation { target: hand; property: "x"; to: 0; duration: 90; easing.type: Easing.OutCubic }
    }
}
