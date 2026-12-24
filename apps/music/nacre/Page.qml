import QtQuick
import Nakar.Parts

// Scrollable Music page: starts below the bar, spans line to line, and leaves room for the bottom dock.
Item {
    id: page
    default property alias content: body.data
    property real foot: Theme.rim
    readonly property alias view: flick
    readonly property real room: width - 2 * Theme.rim
    function toTop() { flick.contentY = 0; }
    anchors.fill: parent
    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: Theme.under + body.height + page.foot + Theme.rim
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: body
            x: Theme.rim
            y: Theme.under
            width: page.room
            spacing: 24
        }
    }
    ScrollBar {
        target: flick
        anchors.right: parent.right
        anchors.rightMargin: 3
        y: Theme.under
        height: Math.max(0, parent.height - y - page.foot)
    }
}
