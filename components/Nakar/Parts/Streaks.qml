import QtQuick
import QtQuick.Shapes

// Page background for angular themes: the page colors, a glow pooled low in the middle and long thin streaks of light crossing it.
// The theme gives `glow` and `streak` in the colors of its apps; without them, only the page. Nothing here moves or is painted again.
Item {
    id: back
    clip: true
    readonly property color streak: Theme.own.streak ?? "transparent" // untranslated
    readonly property color glow: Theme.own.glow ?? "transparent" // untranslated
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.pageTop }
            GradientStop { position: back.streak.a ? 0.35 : 1; color: Theme.pageLow }
        }
    }
    Shape {
        visible: back.glow.a > 0
        anchors.fill: parent
        ShapePath {
            strokeWidth: -1
            PathSvg { path: "M0 0 H" + back.width + " V" + back.height + " H0 Z" }
            fillGradient: RadialGradient {
                centerX: back.width / 2; centerY: back.height * 1.05; focalX: centerX; focalY: centerY
                centerRadius: Math.max(1, back.width, back.height) * 0.7; focalRadius: 0
                GradientStop { position: 0; color: back.glow }
                GradientStop { position: 1; color: Theme.fade(back.glow, 0) }
            }
        }
    }
    // each one: a wide faint halo and a thin bright core, fading at both ends. In fractions of the page
    Repeater {
        model: back.streak.a ? [[0.06, -0.02, 0.42, 0.42, 0.55], [0.40, -0.02, 0.02, 0.36, 0.45], [-0.05, 0.18, 0.62, 1.02, 0.30], [0.55, 1.02, 1.02, 0.42, 0.35], [0.70, -0.02, 1.02, 0.30, 0.22]] : []
        Item {
            id: ray
            required property var modelData
            readonly property real dx: (modelData[2] - modelData[0]) * back.width
            readonly property real dy: (modelData[3] - modelData[1]) * back.height
            x: modelData[0] * back.width; y: modelData[1] * back.height
            width: Math.hypot(dx, dy); transformOrigin: Item.TopLeft
            rotation: Math.atan2(dy, dx) * 180 / Math.PI
            Repeater {
                model: [[10, 0.12], [3, 0.3], [1, 1]]
                Rectangle {
                    required property var modelData
                    readonly property color ink: Theme.fade(back.streak, ray.modelData[4] * modelData[1])
                    y: -height / 2; width: ray.width; height: modelData[0]; antialiasing: true
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop { position: 0; color: Theme.fade(back.streak, 0) }
                        GradientStop { position: 0.45; color: ink }
                        GradientStop { position: 0.55; color: ink }
                        GradientStop { position: 1; color: Theme.fade(back.streak, 0) }
                    }
                }
            }
        }
    }
}
