import QtQuick
import Nakar.Parts

// A Store page: starts below the bar, runs line to line, and scrolls with the wheel.
Item {
    id: page
    default property alias content: body.data
    property real foot: Theme.rim        // area covered by bottom islands
    readonly property alias view: flick
    readonly property real room: width - 2 * Theme.rim
    function toTop() { flick.contentY = 0; }
    anchors.fill: parent
    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width; contentHeight: Theme.under + body.height + page.foot + Theme.rim
        boundsBehavior: Flickable.StopAtBounds
        Column { id: body; x: Theme.rim; y: Theme.under; width: page.room; spacing: 24 }
    }
    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 3; y: Theme.under; height: parent.height - y - page.foot }
}
