import QtQuick
import QtQuick.Effects
import Nakar.Parts
import Nakar.Nacre

// What is behind the letters: the colour of the terminal with a little nacre, and the rings of the logo coming out of a corner. It is drawn once.
// If the theme brings a picture, the picture.
Item {
    id: root
    required property var app
    readonly property real round: Theme.r(20)
    readonly property color base: app.ground
    readonly property bool night: base.hslLightness < .5
    RectangularShadow { visible: !Theme.plain && !Theme.angular; anchors.fill: parent; radius: root.round; blur: 24; offset.y: 6; color: Qt.rgba(0, .05, .07, Theme.dark ? .5 : .18) }
    Rectangle { id: shape; anchors.fill: parent; radius: root.round; color: root.base; layer.enabled: inside.masked; visible: !inside.masked }
    Item {
        id: inside
        readonly property bool masked: root.app.picture !== "" || root.app.prefs.drawing && !Theme.plain
        anchors.fill: parent; visible: masked
        layer.enabled: masked
        layer.effect: MultiEffect { maskEnabled: true; maskSource: shape; maskThresholdMin: .5; maskSpreadAtMin: 1 }
        Rectangle { anchors.fill: parent; color: root.base }
        Image { visible: root.app.picture !== ""; anchors.fill: parent; source: root.app.picture; fillMode: Image.PreserveAspectCrop; asynchronous: true; opacity: root.app.its?.strength ?? .3 }
        Image {
            visible: root.app.picture === ""
            anchors { right: parent.right; bottom: parent.bottom }
            width: Math.min(900, parent.width); height: Math.min(640, parent.height)
            sourceSize: Qt.size(900, 640); fillMode: Image.PreserveAspectCrop; horizontalAlignment: Image.AlignRight; verticalAlignment: Image.AlignBottom
            source: "data:image/svg+xml;utf8," + encodeURIComponent(root.rings())
        }
    }
    Rectangle { anchors.fill: parent; radius: root.round; color: "transparent"; border.width: 1; border.color: Theme.fade(root.night ? "#ffffff" : root.app.paper.text, root.night ? .07 : .1) }

    function rings() {
        const f = c => Qt.color(c).toString(), tones = Theme.angular ? [Theme.red, Theme.red, Theme.red] : ["#ff6b4a", "#b8a6f2", "#2fb9b5"]
        const glow = root.night ? .17 : .13, stroke = root.night ? .13 : .2
        let s = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 640"><defs>'
            + '<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="900" cy="690" r="620"><stop offset="0" stop-color="' + f(tones[0]) + '" stop-opacity="' + glow + '"/><stop offset=".45" stop-color="' + f(tones[1]) + '" stop-opacity="' + glow * .45 + '"/><stop offset="1" stop-color="' + f(tones[2]) + '" stop-opacity="0"/></radialGradient>'
            + '<linearGradient id="l" gradientUnits="userSpaceOnUse" x1="900" y1="640" x2="420" y2="200"><stop offset="0" stop-color="' + f(tones[0]) + '"/><stop offset=".5" stop-color="' + f(tones[1]) + '"/><stop offset="1" stop-color="' + f(tones[2]) + '" stop-opacity="0"/></linearGradient></defs>'
            + '<rect width="900" height="640" fill="url(#g)"/><g fill="none" stroke="url(#l)" stroke-width="1.4">'
        for (let i = 0; i < 9; i++) s += '<ellipse cx="925" cy="690" rx="' + (130 + 70 * i) + '" ry="' + (70 + 62 * i) + '" transform="rotate(38 925 690)" stroke-opacity="' + (stroke * (1 - i / 11)).toFixed(3) + '"/>'
        return s + "</g></svg>"
    }
}
