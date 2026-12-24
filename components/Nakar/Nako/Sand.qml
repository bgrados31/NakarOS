import QtQuick

// One layer of Nako's sand: `front`, the layer in front of it; otherwise, the one behind. Only exists while there is sand.
ShaderEffect {
    id: root
    required property Item host               // Nako
    property bool front: false
    property real k: 1                        // pixels per drawing unit
    readonly property rect area: Qt.rect(-150, -70, 300, 132)
    x: Math.round(host.width / 2 + area.x * k); y: Math.round(host.height + (area.y - 50) * k)
    width: Math.ceil(area.width * k); height: Math.ceil(area.height * k)
    property real stride: area.width / Math.max(1, width) / (Screen.devicePixelRatio || 1)
    property real grid: host.pixel ? Math.max(1, Math.round(host.size / 34)) / k : 0
    property real plane: front ? 1 : 0
    property vector4d zone: Qt.vector4d(area.x, area.y, width / k, height / k)
    property vector4d heap: host.heap
    property vector4d grains: host.grains
    property vector4d castle: host.castle
    property vector4d place: host.heapAt
    vertexShader: "crab.vert.qsb"
    fragmentShader: "sand.frag.qsb"
}
