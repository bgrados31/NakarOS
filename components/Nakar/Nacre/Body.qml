import QtQuick
import Nakar.Parts

// NakarOS window background: the theme surface with nacre reflections.
Item {
    id: body
    property real force: Theme.dark ? 0.55 : 0.6
    Loader { active: Theme.angular; anchors.fill: parent; sourceComponent: Streaks {} }
    Rectangle { anchors.fill: parent; visible: Theme.plain && !Theme.angular; color: Theme.nav }
    ShaderEffect {
        anchors.fill: parent
        visible: !Theme.plain && !Theme.angular
        function v(c) { return Qt.vector4d(c.r, c.g, c.b, 1); }
        property real strength: body.force
        property vector2d zone: Qt.vector2d(width, height)
        property vector4d base: v(Theme.nav)
        property vector4d one: v(Qt.color(Theme.gleam[0]))
        property vector4d two: v(Qt.color(Theme.gleam[1]))
        property vector4d three: v(Qt.color(Theme.gleam[2]))
        fragmentShader: Qt.resolvedUrl("shaders/nacre.frag.qsb")
    }
}
