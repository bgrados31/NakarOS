// A glass sheet with several drops. "drops" are items: the glass tracks their position and size.
import QtQuick

Item {
    id: root
    required property var nakar
    required property var screen          // screen where the window is
    property list<Item> drops
    property point origin: Qt.point(0, 0) // corner of this piece on the screen
    property real melt: 26
    property real bevel: 15
    property color tint: Qt.alpha(nakar.theme.colors.surface, .46)
    readonly property bool flat: nakar.quality === "light"

    function bbox(i) { const g = drops[i]; return g && g.visible && !g.bare ? Qt.vector4d(g.x, g.y, g.width, g.height) : Qt.vector4d(0, 0, 0, 0) }
    function radius(i) { return drops[i]?.radius ?? 0 }

    // Without acceleration: flat, opaque sheets. Same order and same size.
    Repeater {
        model: root.flat ? root.drops : []
        Rectangle {
            required property var modelData
            visible: modelData.visible && !modelData.bare
            x: modelData.x; y: modelData.y; width: modelData.width; height: modelData.height
            radius: Math.min(modelData.radius, height / 2)
            color: root.nakar.theme.colors.surface; border { width: 1; color: Qt.alpha(root.nakar.theme.colors.text, .10) }
        }
    }
    Image {
        id: preview
        visible: false
        source: root.flat ? "" : root.nakar.wallpaper.still
        sourceSize.height: root.nakar.quality === "complete" ? 800 : 540
        mipmap: true; smooth: true
        // Read apart, so nothing stops when the wallpaper changes; meanwhile the glass keeps the one it had
        asynchronous: true; retainWhileLoading: true
        property bool any: status === Image.Ready
        onStatusChanged: any = status === Image.Ready || any && status === Image.Loading
    }
    ShaderEffect {
        anchors.fill: parent
        visible: !root.flat && preview.any
        property var background: preview
        property real melt: root.melt
        property real bevel: root.bevel
        property real thin: root.nakar.quality === "complete" ? 1 : 0
        property vector2d zone: Qt.vector2d(width, height)
        property vector2d origin: Qt.vector2d(root.origin.x, root.origin.y)
        property vector2d monitor: Qt.vector2d(root.screen?.width ?? 1, root.screen?.height ?? 1)
        property vector2d image: Qt.vector2d(preview.implicitWidth || 1, preview.implicitHeight || 1)
        property vector4d tint: Qt.vector4d(root.tint.r, root.tint.g, root.tint.b, root.tint.a)   // since color would arrive premultiplied
        property vector4d g0: root.bbox(0)
        property vector4d g1: root.bbox(1)
        property vector4d g2: root.bbox(2)
        property vector4d g3: root.bbox(3)
        property vector4d g4: root.bbox(4)
        property vector4d g5: root.bbox(5)
        property vector4d ra: Qt.vector4d(root.radius(0), root.radius(1), root.radius(2), root.radius(3))
        property vector4d rb: Qt.vector4d(root.radius(4), root.radius(5), 0, 0)
        vertexShader: "crystal.vert.qsb"
        fragmentShader: "crystal.frag.qsb"
    }
}
