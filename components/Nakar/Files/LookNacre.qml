import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Quick look in NakarOS: the file enlarged and two islands at the top, what it is and what you can do.
QuickLook {
    id: ql
    headroom: 60
    ground: Theme.fade(Theme.nav, 0.965)
    Item {
        x: 12; y: 12; height: 44; width: Math.min(words.wide + 70, ql.width - tray.width - 36)
        MouseArea { anchors.fill: parent }
        Glass { anchors.fill: parent }
        VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: ql.entry ? ql.entry.icon : "file"; size: 21; color: Theme.accentText }
        Column {
            id: words
            x: 46; anchors.verticalCenter: parent.verticalCenter; width: parent.width - x - 18
            readonly property real wide: Math.max(name.implicitWidth, more.implicitWidth)
            Say { id: name; width: parent.width; title: true; size: 15; elide: Text.ElideMiddle; text: ql.entry ? ql.entry.name : "" }
            Say { id: more; width: parent.width; quiet: true; size: 11.5; text: ql.detail }
        }
    }
    Item {
        id: tray
        anchors.right: parent.right; anchors.rightMargin: 12; y: 12; height: 44; width: row.implicitWidth + 8
        MouseArea { anchors.fill: parent }
        Glass { anchors.fill: parent }
        Row {
            id: row
            x: 4; y: 4; spacing: 2
            RoundButton { visible: ql.width >= 520; icon: "back"; tip: qsTr("Previous  ·  ←"); enabled: ql.canBack; onClicked: ql.step(-1) }
            RoundButton { visible: ql.width >= 520; icon: "forward"; tip: qsTr("Next  ·  →"); enabled: ql.canNext; onClicked: ql.step(1) }
            RoundButton { filled: true; label: qsTr("Open"); tip: qsTr("Enter"); onClicked: ql.open() }
            RoundButton { icon: "close"; tip: qsTr("Close  ·  Space"); onClicked: ql.close() }
        }
    }
}
