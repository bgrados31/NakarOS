import QtQuick
import Nakar.Parts

// A widget's photo, full and uncropped on a soft background. If it has no photo, its icon.
Rectangle {
    id: photo
    property var info: null
    property real air: 8
    radius: Theme.r(12)
    color: Theme.creamA(0.05)
    Image {
        id: pic
        anchors.fill: parent; anchors.margins: photo.air
        source: photo.info && photo.info.preview ? photo.info.preview : ""
        visible: status === Image.Ready
        fillMode: Image.PreserveAspectFit
        sourceSize.width: 480
        asynchronous: true; smooth: true; mipmap: true
    }
    VIcon { anchors.centerIn: parent; visible: !pic.visible; name: photo.info ? photo.info.icon : "window"; size: Math.min(28, photo.height * 0.5); color: Theme.muted }
}
