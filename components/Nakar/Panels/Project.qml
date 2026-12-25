// Sharing the picture with a projector or a second screen: the four ways, with the one there is marked. Arrows, 1 to 4, Enter, or Super+P again.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var way: nakar.projection
    readonly property var words: ({
        pc: way.main?.own === false ? qsTr("Main screen only") : qsTr("This computer only"), mirror: qsTr("Duplicate"), extend: qsTr("Extend"), second: qsTr("Second screen only")
    })
    spacing: 14
    Column {
        width: parent.width; spacing: 2
        Say { title: true; size: 20; text: qsTr("Project") }
        Say {
            width: parent.width; elide: Text.ElideRight; quiet: !root.way.error; size: 13; color: root.way.error ? Theme.red : Theme.muted
            text: root.way.error || (root.way.mode === "" ? qsTr("Looking for screens…") : root.way.alone ? qsTr("There is only one screen. Connect the other one") : qsTr("Connected: %1").arg(root.way.others.map(o => o.label).join(", ")))
        }
    }
    Row {
        id: row
        width: parent.width; spacing: 10; focus: true
        Component.onCompleted: forceActiveFocus()
        Keys.onPressed: e => {
            const k = e.key
            if (k === Qt.Key_Right || k === Qt.Key_Tab || k === Qt.Key_Down) root.way.step(1)
            else if (k === Qt.Key_Left || k === Qt.Key_Backtab || k === Qt.Key_Up) root.way.step(-1)
            else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space) root.way.choose(root.way.index)
            else if (k >= Qt.Key_1 && k <= Qt.Key_4) root.way.choose(k - Qt.Key_1)
            else return
            e.accepted = true
        }
        Repeater {
            model: root.way.modes
            Rectangle {
                id: one
                required property string modelData
                required property int index
                readonly property bool on: root.way.mode === modelData
                readonly property bool chosen: root.way.index === index && root.way.usable(index)
                width: (row.width - 30) / 4; height: 132; radius: Theme.radius
                opacity: root.way.usable(index) ? 1 : .4
                color: Theme.fade(on ? Theme.red : Theme.panel, on ? .16 : zone.containsMouse ? .95 : .6)
                border { width: chosen ? 2 : 0; color: Theme.red }
                Accessible.role: Accessible.RadioButton; Accessible.name: root.words[modelData]; Accessible.checked: on
                component Screen: Rectangle { property bool lit: true; width: 40; height: 28; radius: 4; color: lit ? Theme.fade(Theme.cream, .14) : "transparent"; border { width: 2; color: lit ? Theme.cream : Theme.fade(Theme.cream, .28) } }
                Item {
                    anchors.horizontalCenter: parent.horizontalCenter; y: 24; width: 88; height: 40
                    readonly property bool twin: one.modelData === "mirror"
                    Screen { x: parent.twin ? 32 : 0; y: parent.twin ? 0 : 6; lit: one.modelData !== "second" }
                    Screen { x: parent.twin ? 16 : 48; y: parent.twin ? 12 : 6; lit: one.modelData !== "pc"; color: parent.twin ? Qt.tint(Theme.panel, Theme.fade(Theme.cream, .14)) : lit ? Theme.fade(Theme.cream, .14) : "transparent" }
                }
                Say { x: 8; y: 82; width: parent.width - 16; height: 36; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; wrapMode: Text.WordWrap; size: 13; text: root.way.busy === one.modelData ? qsTr("Changing…") : root.words[one.modelData] }
                MouseArea { id: zone; anchors.fill: parent; enabled: root.way.usable(one.index); hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.way.choose(one.index) }
            }
        }
    }
}
