import QtQuick
import Nakar.Parts

// A file without its own image: a sheet with its kind's icon and color, and its format if it fits.
Item {
    id: icon
    property real size: 80
    property string cat: "other"
    property string suffix: ""
    property string glyph: Kinds.glyph(cat)
    property color tint: Kinds.tint(cat, suffix)
    readonly property real u: size / 80
    readonly property color ink: Theme.dark ? Theme.mix(tint, "#ffffff", 0.15) : Theme.mix(tint, "#0b2a33", tint.hslLightness > 0.55 ? 0.42 : 0.12)
    implicitWidth: size; implicitHeight: size
    Rectangle {
        anchors.centerIn: parent; width: 56 * icon.u; height: 70 * icon.u; radius: 11 * icon.u
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.dark ? Theme.mix(Theme.panel, "#ffffff", 0.1) : "#ffffff" }
            GradientStop { position: 1; color: Theme.mix(Theme.dark ? Theme.panel : "#ffffff", icon.tint, Theme.dark ? 0.2 : 0.16) }
        }
        border.width: 1; border.color: Theme.creamA(0.1)
        readonly property bool worded: icon.size >= 56 && icon.suffix !== "" && icon.suffix.length <= 5
        VIcon { anchors.horizontalCenter: parent.horizontalCenter; y: (parent.height - height) / 2 - (parent.worded ? 8 * icon.u : 0); name: icon.glyph; size: 29 * icon.u; weight: 1.8; color: icon.ink }
        Say { visible: parent.worded; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: 7 * icon.u; text: icon.suffix.toUpperCase(); size: Math.max(8, Math.round(10.5 * icon.u)); strong: 740; color: icon.ink }
    }
}
