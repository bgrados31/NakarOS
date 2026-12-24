import QtQuick
import Nakar.Parts

// Two columns of panels when the window has room, and stacked when it does not. Avoids the full-width card with a
// name on the left, a button on the right, and nothing in between. Duo { …main…  side: [ …side… ] }
Item {
    id: duo
    default property alias main: a.data
    property alias side: b.data
    property real want: 420              // minimum width of the main column
    property real aside: 0               // width of the side column; 0 makes both equal
    property real air: 24                // gap between a panel and the one below it
    property bool alone: false           // nothing on the side: main fills the full width
    readonly property bool split: !alone && width >= want + (aside || want) + Theme.gutter
    readonly property real sideW: Math.round(aside || (width - Theme.gutter) / 2)
    width: parent ? parent.width : 0
    height: split ? Math.max(a.height, b.height) : a.height + (!alone && b.height > 0 ? b.y - a.height + b.height : 0)
    Column { id: a; objectName: "column"; width: duo.split ? duo.width - duo.sideW - Theme.gutter : duo.width; spacing: duo.air }
    Column {
        id: b
        objectName: "column"; visible: !duo.alone
        x: duo.split ? duo.width - width : 0; y: duo.split || a.height <= 0 ? 0 : a.height + duo.air
        width: duo.split ? duo.sideW : duo.width; spacing: duo.air
    }
}
