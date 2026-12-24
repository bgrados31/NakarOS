import QtQuick
import Nakar.Parts

// Bottom island that rises when needed (multi-select, photo view). Its content sits in a row.
Item {
    id: bar
    default property alias content: row.data
    property bool shown: true
    property Item behind: null
    property real rise: Theme.rim
    readonly property real most: parent ? parent.width - 2 * Theme.rim : 9999
    anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
    width: Math.min(row.implicitWidth + 12, most); height: 48
    y: (parent ? parent.height : 0) - (shown ? height + rise : -8)
    opacity: shown ? 1 : 0
    visible: opacity > 0
    z: 45
    Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
    Behavior on opacity { NumberAnimation { duration: 160 } }
    MouseArea { anchors.fill: parent }
    Glass { anchors.fill: parent; behind: bar.behind }
    Flickable {
        anchors.fill: parent; anchors.margins: 6
        contentWidth: row.implicitWidth; interactive: contentWidth > width; clip: interactive
        Row { id: row; height: parent.height; spacing: 2 }
    }
}
