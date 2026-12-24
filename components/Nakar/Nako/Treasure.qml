import QtQuick

// One of Nako's treasures, or something for its beach (`art`, from base/Treasures.qml). Idle, it costs nothing: drawn once.
Item {
    id: root
    property int art: 1
    property color tone: "#ff6b4a"
    property bool pixel: false
    property bool missing: false             // not yet found: silhouette only
    property bool night: false
    property color shade: "#33000000"        // silhouette color
    implicitWidth: 64; implicitHeight: width
    opacity: missing ? shade.a : 1
    ShaderEffect {
        // Drawn larger and downscaled for fine detail. In pixel mode, the reverse: small and upscaled without smoothing
        readonly property int dots: root.pixel ? Math.max(16, Math.min(48, Math.round(root.width / 3))) : Math.min(1024, Math.ceil(root.width * (Screen.devicePixelRatio || 1) * (root.width > 200 ? 2 : 3)))
        anchors.fill: parent; blending: true
        layer { enabled: true; textureSize: Qt.size(dots, dots); smooth: !root.pixel; mipmap: !root.pixel }
        property real stride: 100 / Math.max(1, dots)
        property real what: root.art
        property real silhouette: root.missing ? 1 : 0
        property real nightfall: root.night ? 1 : 0
        readonly property color paint: root.missing ? Qt.rgba(root.shade.r, root.shade.g, root.shade.b, 1) : root.tone.hslLightness > .80 ? "#2fa3b1" : root.tone
        property vector4d ownShade: Qt.vector4d(paint.r, paint.g, paint.b, 1)
        vertexShader: Qt.resolvedUrl("crab.vert.qsb")
        fragmentShader: Qt.resolvedUrl("treasure.frag.qsb")
    }
}
