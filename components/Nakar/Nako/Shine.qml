import QtQuick

// Heart or star eyes, layered over Nako's. Only exist while active.
Item {
    id: root
    required property Item host              // Nako
    property real k: 1                       // pixels per drawing unit
    property vector4d at                     // x, y of each eye
    property real turn: 0
    property real open: 1
    property real beat: 0
    Repeater {
        model: 2
        ShaderEffect {
            required property int index
            width: Math.ceil(32 * root.k); height: width
            x: (index ? root.at.z : root.at.x) - width / 2; y: (index ? root.at.w : root.at.y) - height / 2
            property real stride: 32 / Math.max(1, width) / (Screen.devicePixelRatio || 1)
            property real grid: root.host.pixel ? Math.max(1, Math.round(root.host.size / 34)) / root.k : 0
            property real shape: root.host.shape
            property real late_: root.beat
            property real opened: root.open
            property real spin: root.turn
            vertexShader: "crab.vert.qsb"
            fragmentShader: "shine.frag.qsb"
        }
    }
}
