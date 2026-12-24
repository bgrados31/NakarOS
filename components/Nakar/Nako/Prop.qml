import QtQuick

// One layer of Nako's props (board, umbrella, fishing rod, and what it catches or buries): `front`, the layer in front. Only exists while any prop is active.
ShaderEffect {
    id: root
    required property Item host               // Nako
    property bool front: false
    property real k: 1                        // pixels per drawing unit
    readonly property rect area: Qt.rect(-150, -150, 300, 214)
    x: Math.round(host.width / 2 + area.x * k); y: Math.round(host.height + (area.y - 50) * k)
    width: Math.ceil(area.width * k); height: Math.ceil(area.height * k)
    // At 2× and downscaled, like Nako when wearing something
    readonly property real dpr: Screen.devicePixelRatio || 1
    readonly property bool fine: !host.pixel && host.size <= 220
    layer.enabled: fine; layer.smooth: true; layer.textureSize: Qt.size(Math.ceil(width * 2 * dpr), Math.ceil(height * 2 * dpr))
    property real stride: area.width / Math.max(1, width) / dpr / (fine ? 2 : 1)
    property real grid: host.pixel ? Math.max(1, Math.round(host.size / 34)) / k : 0
    property real plane: front ? 1 : 0
    property vector4d zone: Qt.vector4d(area.x, area.y, width / k, height / k)
    // Matches Nako; if white, sea green so the stripes stay visible
    readonly property color paint: host.skin.hslLightness > .78 ? "#2fa3b1" : host.skin
    property vector4d shade: Qt.vector4d(paint.r, paint.g, paint.b, 1)
    property vector4d parasol: host.shade
    property vector4d table: host.board
    property vector4d rod: host.rod
    property vector4d load: host.load
    property vector4d extra: host.loadMore
    vertexShader: "crab.vert.qsb"
    fragmentShader: "prop.frag.qsb"
    // Any treasure
    Loader {
        active: root.front && root.host.load.w > 100 && root.host.loadMore.x > .02
        sourceComponent: Treasure {
            art: Math.round(root.host.load.w) - 100; tone: root.paint; pixel: root.host.pixel
            width: Math.round(46 * root.k); height: width; scale: root.host.loadMore.x
            x: (root.host.load.x - root.area.x) * root.k - width / 2; y: (root.host.load.y - root.area.y) * root.k - height / 2; rotation: root.host.load.z * 57.3
            layer.enabled: root.host.loadMore.z > .5; opacity: root.host.loadMore.z > .5 && root.host.load.y > 40 ? 0 : 1
        }
    }
    // What is fished up carries the face of whoever sent it
    Image {
        visible: root.front && root.host.catchIcon.toString() !== "" && root.host.load.w === 1 && root.host.loadMore.x > .3 && status === Image.Ready
        source: root.front ? root.host.catchIcon : ""
        width: Math.round(17 * root.k * root.host.loadMore.x); height: width; sourceSize: Qt.size(48, 48)
        x: (root.host.load.x - root.area.x) * root.k - width / 2; y: (root.host.load.y + 1 - root.area.y) * root.k - height / 2
        rotation: root.host.load.z * 57.3
    }
}
