import QtQuick

// Draws `photo` with the adjustments in `e`. The math matches `nakar photo adjust`.
ShaderEffect {
    property var photo
    property var e: ({})
    property real light: e.light || 0
    property real contrast: e.contrast || 0
    property real high: e.high || 0
    property real shade: e.shade || 0
    property real sat: e.sat || 0
    property real warm: e.warm || 0
    property real tint: e.tint || 0
    property real fade: e.fade || 0
    property real vig: e.vig || 0
    property real before: 0
    property vector4d cut: Qt.vector4d(0, 0, 1, 1)
    fragmentShader: Qt.resolvedUrl("shaders/adjust.frag.qsb")
}
