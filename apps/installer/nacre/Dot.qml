// The mark of what is chosen.
import QtQuick
import Nakar.Parts

Rectangle {
    property bool on: false
    width: 22; height: 22; radius: 11; color: on ? Theme.red : "transparent"; border { width: on ? 0 : 1.5; color: Theme.creamA(0.25) }
    VIcon { visible: parent.on; anchors.centerIn: parent; name: "check"; size: 14; color: Theme.redText }
}
