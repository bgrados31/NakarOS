import QtQuick
import QtQuick.Effects
import Nakar.Parts

// Glass of an island. `behind` is what is blurred underneath and cannot contain it; without it, a flat pane.
// Used as a background: Glass { anchors.fill: parent }.
Item {
    id: glass
    property Item behind: null
    property real radius: Theme.r(height / 2)
    property real tint: Theme.dark ? 0.66 : 0.62          // how opaque it is
    property color color: Theme.panel
    property bool shadow: true
    readonly property bool flat: Theme.plain || Theme.angular   // angular themes have plates, not glass
    readonly property bool sees: !!behind && !flat && visible && width > 0 && height > 0
    // where it lands over `behind`; recomputed when it or its ancestor moves
    readonly property point at: {
        let deps = 0;
        for (let i = glass; i && i !== behind; i = i.parent) deps += i.x + i.y;
        return behind ? glass.mapToItem(behind, 0, 0) : Qt.point(0, 0);
    }
    RectangularShadow {
        visible: glass.shadow && !glass.flat
        anchors.fill: parent; radius: Math.min(glass.radius, height / 2)
        blur: 22; offset.y: 5
        color: Theme.dark ? Qt.rgba(0, 0, 0, 0.42) : Qt.rgba(0.02, 0.2, 0.25, 0.16)
    }
    ShaderEffectSource {
        id: under
        visible: false
        anchors.fill: parent
        sourceItem: glass.sees ? glass.behind : null
        sourceRect: Qt.rect(glass.at.x, glass.at.y, glass.width, glass.height)
        textureSize: Qt.size(Math.max(8, Math.ceil(glass.width / 6)), Math.max(8, Math.ceil(glass.height / 6)))
        smooth: true
    }
    Rectangle { visible: glass.flat; anchors.fill: parent; radius: Math.min(glass.radius, height / 2); color: glass.color; border.width: 1; border.color: Theme.creamA(0.12) }
    ShaderEffect {
        visible: !glass.flat
        anchors.fill: parent
        property var beneath: under
        property real radio: glass.radius
        property vector2d zone: Qt.vector2d(width, height)
        property vector4d dye: Qt.vector4d(glass.color.r, glass.color.g, glass.color.b, glass.tint)
        property vector4d blade: Theme.dark ? Qt.vector4d(0, 0, 0, 0.3) : Qt.vector4d(0.02, 0.15, 0.18, 0.16)
        property real has: glass.sees ? 1 : 0
        property real night: Theme.dark ? 1 : 0
        fragmentShader: Qt.resolvedUrl("shaders/glass.frag.qsb")
    }
}
