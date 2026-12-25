import QtQuick
import Nakar.Parts

// Image that fills its box with rounded corners. While loading, or without an image, shows a color with its icon:
// `seed` (album name, path…) gives each one its own nacre tint.
Item {
    id: pic
    property alias source: img.source
    property alias status: img.status
    property real radius: Theme.r(12)
    property real zoom: 1
    property bool cover: true            // fills the box; otherwise, fits whole
    property string seed: ""
    property string icon: ""
    property real pixels: 0              // size used when reading from disk; 0 uses the box size
    property bool dim: false
    readonly property bool ready: img.status === Image.Ready
    readonly property alias image: img
    readonly property var tones: { let h = 7; for (let i = 0; i < seed.length; i++) h = (h * 31 + seed.charCodeAt(i)) >>> 0; const all = ["#ff9d7a", "#4cc3bd", "#b7a4f5", "#f2c078", "#7fb4e8", "#f093b0"]; return [all[h % 6], all[(h >>> 5) % 6]]; }
    Rectangle {
        visible: !pic.ready
        anchors.fill: parent; radius: pic.radius
        gradient: Gradient {
            GradientStop { position: 0; color: pic.seed ? Theme.mix(Theme.panel, pic.tones[0], Theme.dark ? 0.42 : 0.5) : Theme.creamA(0.07) }
            GradientStop { position: 1; color: pic.seed ? Theme.mix(Theme.panel, pic.tones[1], Theme.dark ? 0.24 : 0.3) : Theme.creamA(0.07) }
        }
        VIcon { visible: pic.icon !== "" && img.status !== Image.Loading; anchors.centerIn: parent; name: pic.icon || "image"; size: Math.min(48, parent.height * 0.36); color: Theme.creamA(0.7) }
    }
    Image {
        id: img
        visible: false
        asynchronous: true; mipmap: true; smooth: true
        readonly property int side: pic.pixels > 0 ? pic.pixels : Math.ceil(Math.max(pic.width, pic.height) * 1.5 / 64) * 64
        sourceSize: Qt.size(side, side)
        fillMode: Image.PreserveAspectCrop
    }
    ShaderEffect {
        anchors.fill: parent
        visible: pic.ready
        property var photo: img
        property real radio: pic.radius
        property vector2d zone: Qt.vector2d(width, height)
        property vector2d picture: Qt.vector2d(img.implicitWidth || 1, img.implicitHeight || 1)
        property real zoom: pic.zoom
        property real full: pic.cover ? 1 : 0
        fragmentShader: Qt.resolvedUrl("shaders/photo.frag.qsb")
        opacity: pic.dim ? 0.5 : 1
        Behavior on zoom { enabled: !Theme.plain; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
    }
}
