import QtQuick
import Nakar.Parts

// A section with its title and panel, for Pairs: the panel always extends to the bottom so two neighbors end on the same line.
// Inside go 48px rows (Toggle, PickRow, FieldRow), which already bring their margin. Anything else goes in a FieldRow with `below`.
Item {
    id: section
    default property alias content: body.data
    property alias tools: head.tools
    property string title: ""
    property string count: ""
    property bool whole: false           // spans the full row: a long list, a plan, a table
    property bool stretch: true          // false on empty sections to avoid stretching the card to the neighbor's height
    property bool picked: false
    property Item pairs: null            // set by Pairs
    objectName: "pair"
    // in angular themes the title goes inside the panel, on its line
    readonly property real inset: Theme.angular ? 16 : 0
    implicitHeight: body.y + body.implicitHeight + 8
    width: pairs ? pairs.cell(whole) : parent ? parent.width : 0
    height: implicitHeight
    Slab { y: section.inset ? 0 : head.height; width: parent.width; height: parent.height - y; picked: section.picked }
    SectionHead { id: head; x: section.inset; y: Theme.angular ? 8 : 0; width: parent.width - 2 * x; text: section.title; count: section.count }
    Column { id: body; x: 8; y: head.y + head.height + (Theme.angular ? 0 : 8); width: parent.width - 16 }
}
