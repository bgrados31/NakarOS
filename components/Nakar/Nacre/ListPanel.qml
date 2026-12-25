import QtQuick
import Nakar.Parts

// List inside its panel, line by line.
Item {
    id: panel
    default property alias content: rows.data
    property real pad: 8
    objectName: "wide"
    width: parent ? parent.width : 0; height: rows.height + 2 * pad
    Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
    Column { id: rows; y: panel.pad; width: parent.width }
}
