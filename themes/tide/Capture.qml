// The picker of what to capture, in nacre: the sea around it, an iridescent line with a pearl on each corner, and a round lens.
import QtQuick
import Nakar.Panels

Picker {
    id: root
    readonly property bool shaded: nakar.quality !== "light"
    frame: shaded ? nacre : null
    lens: shaded ? drop : null

    Component {
        id: nacre
        ShaderEffect {
            property vector2d zone: Qt.vector2d(width, height)
            // The whole screen is framed from inside, so that its line can be seen
            readonly property real inset: root.cap.target === "screen" ? 12 : 0
            property vector4d cut: Qt.vector4d(root.cut.x + inset, root.cut.y + inset, root.cut.width - 2 * inset, root.cut.height - 2 * inset)
            property real marked: root.marked ? 1 : 0
            property real pearls: root.resizable ? 1 : 0
            property real live: root.cap.video ? 1 : 0
            property real veil: inset ? 0 : .56
            vertexShader: "crystal.vert.qsb"
            fragmentShader: "nacre.frag.qsb"
        }
    }
    Component {
        id: drop
        ShaderEffect {
            property var shot: root.shot
            property vector2d zone: Qt.vector2d(root.width, root.height)
            property vector2d at: Qt.vector2d(root.curX, root.curY)
            property real side: width
            property real zoom: 5
            property real live: root.cap.video ? 1 : 0
            vertexShader: "crystal.vert.qsb"
            fragmentShader: "lens.frag.qsb"
        }
    }
}
