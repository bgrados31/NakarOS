import QtQuick
import Nakar.Widgets

// Nako's beach. Same one decorated in its nook: what is placed in one shows in the other.
Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")
    readonly property bool alive: options.alive !== false && nakar.mascot.enabled
    function open() { nakar.show("nook") }
}
