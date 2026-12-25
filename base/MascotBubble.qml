// Nako's speech bubble on the desktop. What goes inside is Nakar.Nako/Chat.
import QtQuick
import Nakar.Nako

Item {
    id: root
    required property var nakar
    readonly property var c: Object.assign({}, nakar.theme.colors, nakar.mascot.own.bubble)
    readonly property int pad: 16
    property real tail: width / 2
    readonly property alias typing: talk.mouthing
    width: Math.max(60, talk.wanted + pad * 2)
    height: sheet.height + 11
    function focusField() { talk.focusField() }

    transformOrigin: Item.Bottom
    scale: visible ? 1 : .9
    Behavior on scale { enabled: root.nakar.prefs.animations; NumberAnimation { duration: 170; easing.type: Easing.OutBack } }
    Rectangle {     // the tail, behind the sheet
        x: Math.max(24, Math.min(root.width - 24, root.tail)) - 8; y: sheet.height - 10; width: 16; height: 16; radius: 3; rotation: 45
        color: root.c.raised; border { width: 1; color: Qt.alpha(root.c.text, .12) }
    }
    Rectangle {
        id: sheet
        width: parent.width; height: talk.implicitHeight + root.pad * 2 - 4
        radius: Math.min(20, Math.max(6, root.nakar.theme.radius)); color: root.c.raised
        border { width: 1; color: Qt.alpha(root.c.text, .12) }
        Chat { id: talk; nakar: root.nakar; c: root.c; open: root.visible; x: root.pad; y: root.pad - 2; width: parent.width - root.pad * 2; height: implicitHeight }
    }
}
