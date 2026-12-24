import QtQuick
import QtQuick.Effects

// A viewer backdrop: the viewed image, blurred, with a veil so text stays readable.
Item {
    id: back
    property url source
    property real shade: 0.22            // how much it darkens (or lightens in a light theme)
    property color empty: "transparent"  // glow when there is no image
    Image {
        id: scene
        anchors.fill: parent
        source: back.source; fillMode: Image.PreserveAspectCrop
        sourceSize.width: 640
        asynchronous: true; visible: false
    }
    MultiEffect {
        anchors.fill: parent
        source: scene
        blurEnabled: true; blur: 1.0; blurMax: 64
        brightness: Theme.dark ? -back.shade : back.shade; saturation: -0.1
        opacity: scene.status === Image.Ready ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 200 } }
    }
    Rectangle {
        anchors.fill: parent
        opacity: scene.status === Image.Ready ? 0 : 1
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Theme.fade(back.empty, back.empty.a * 0.1) }
            GradientStop { position: 0.6; color: "transparent" }
        }
    }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Theme.navA(0.6) }
            GradientStop { position: 0.35; color: Theme.navA(Theme.dark ? 0.15 : 0.35) }
            GradientStop { position: 1; color: Theme.navA(Theme.dark ? 0.25 : 0.4) }
        }
    }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.6; color: "transparent" }
            GradientStop { position: 1; color: Theme.navA(0.55) }
        }
    }
}
