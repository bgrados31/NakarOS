import QtQuick
import Nakar.Parts

// A nacre folder. `glyph`, its icon (music, photos…); `open`, something is about to be dropped inside.
Item {
    id: icon
    property real size: 80
    property string glyph: ""
    property color tint: "#4cc3bd"
    property bool open: false
    readonly property real u: size / 80
    readonly property color deep: Theme.mix(Theme.dark ? "#1a1a1d" : "#ffffff", tint, Theme.dark ? 0.62 : 0.72)
    readonly property color soft: Theme.mix(Theme.dark ? "#2f2f34" : "#ffffff", tint, Theme.dark ? 0.5 : 0.42)
    implicitWidth: size; implicitHeight: size
    Item {
        anchors.centerIn: parent; width: 72 * icon.u; height: 58 * icon.u
        // the tab, back sheet, a paper, and front sheet
        Rectangle { width: 32 * icon.u; height: 24 * icon.u; radius: 8 * icon.u; color: Qt.darker(icon.deep, 1.1) }
        Rectangle { y: 7 * icon.u; width: parent.width; height: parent.height - y; radius: 10 * icon.u; color: Qt.darker(icon.deep, 1.1) }
        Rectangle { visible: icon.size >= 40; x: 5 * icon.u; y: (icon.open ? 4 : 11) * icon.u; width: parent.width - 2 * x; height: 24 * icon.u; radius: 6 * icon.u; color: Theme.dark ? "#cfe6e4" : "#ffffff"; Behavior on y { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } } }
        Rectangle {
            y: (icon.open ? 21 : 16) * icon.u; width: parent.width; height: parent.height - y; radius: 10 * icon.u
            Behavior on y { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
            gradient: Gradient { GradientStop { position: 0; color: icon.soft } GradientStop { position: 1; color: icon.deep } }
            Rectangle { visible: icon.size >= 40; x: 9 * icon.u; y: 1.2 * icon.u; width: parent.width - 2 * x; height: Math.max(1, 1.6 * icon.u); radius: height / 2; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.22 : 0.65) }
            VIcon { visible: icon.glyph !== "" && icon.size >= 22; anchors.centerIn: parent; name: icon.glyph || "folder"; size: 23 * icon.u; weight: 2.1; color: Theme.dark ? Qt.rgba(1, 1, 1, 0.82) : Theme.mix(icon.deep, "#0b3a42", 0.72) }
        }
    }
}
