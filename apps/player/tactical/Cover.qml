import QtQuick
import Nakar.Parts

// The cover floating over the scene with its shadow and thin light edge (as Galería's picture).
// No art: the V over the violet of the tier; a file that cannot be read: a red mark.
Item {
    id: root
    property string source: ""
    property bool failed: false

    FloatShadow { anchors.fill: parent }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.soundLow }
            GradientStop { position: 1; color: Theme.panel }
        }
        VIcon {
            anchors.centerIn: parent
            visible: pic.status !== Image.Ready
            name: root.failed ? "plus" : "mark"; rotation: root.failed ? 45 : 0
            size: root.width * 0.32
            color: root.failed ? Theme.red : Theme.fade(Theme.violet, 0.55)
        }
    }
    Image {
        id: pic
        anchors.fill: parent
        source: root.source
        fillMode: Image.PreserveAspectCrop
        sourceSize.width: 800
        asynchronous: true; smooth: true; mipmap: true
        opacity: status === Image.Ready ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 220 } }
    }
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.lineA(0.16) }
}
