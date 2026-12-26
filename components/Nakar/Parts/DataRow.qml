import QtQuick

// A value with its label. In tight spaces, or with `stacked`, the value goes below.
Item {
    id: row
    property string name: ""
    property string value: ""
    property bool stacked: width < 220
    property bool line: true
    property bool alignRight: false
    property real nameWidth: 118
    property int maxLines: 6
    property color valueColor: Theme.cream
    readonly property alias valueItem: val
    implicitHeight: stacked ? key.implicitHeight + val.implicitHeight + 12 : Math.max(30, val.implicitHeight + 12)
    Rectangle { visible: row.line; anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.07) }
    Text {
        id: key
        y: row.stacked ? 4 : (row.height - height) / 2
        width: row.stacked ? row.width : row.nameWidth; elide: Text.ElideRight
        text: row.name; color: Theme.muted; font.family: Theme.cond; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: Theme.angular ? 1.4 : 0.4; font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
    }
    Text {
        id: val
        x: row.stacked ? 0 : row.nameWidth; y: row.stacked ? key.y + key.implicitHeight + 1 : (row.height - height) / 2
        width: row.width - x
        horizontalAlignment: row.alignRight && !row.stacked ? Text.AlignRight : Text.AlignLeft
        wrapMode: row.maxLines > 1 ? Text.WrapAtWordBoundaryOrAnywhere : Text.NoWrap; maximumLineCount: row.maxLines
        elide: row.maxLines > 1 ? Text.ElideRight : Text.ElideMiddle
        text: row.value; color: row.valueColor; font.family: Theme.ui; font.pixelSize: 13
    }
}
