import QtQuick
import Nakar.Parts

// The face of an app in NakarOS: the nacre background, the content (blurred under the islands), and the islands on top.
Item {
    id: shell
    default property alias page: content.data
    property alias islands: over.data
    readonly property alias behind: under
    property alias backdrop: ground.data
    anchors.fill: parent
    Item {
        id: under
        anchors.fill: parent
        Body { anchors.fill: parent }
        Item { id: ground; anchors.fill: parent }
        Item { id: content; anchors.fill: parent }
    }
    Item { id: over; anchors.fill: parent }
}
