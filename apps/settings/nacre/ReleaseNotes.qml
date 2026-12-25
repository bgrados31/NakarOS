import QtQuick
import Nakar.Parts
import Nakar.Nacre

// What a version of NakarOS brings: a sentence and, below, its lists with the names in one column and the points in another.
Column {
    id: notes
    property var release: ({})
    property bool brief: false           // only what has to be known first
    readonly property real names: width < 420 ? 0 : 112
    readonly property var groups: [
        { key: "attention", name: qsTr("Before you update") },
        { key: "new", name: qsTr("New", "changes") },
        { key: "better", name: qsTr("Better", "changes") },
        { key: "fixed", name: qsTr("Fixed", "changes") }
    ].filter(g => (release[g.key] || []).length > 0 && (!brief || g.key === "attention"))
    width: parent ? parent.width : 0
    spacing: 12
    bottomPadding: 10

    Say { visible: text !== "" && !notes.brief; width: parent.width; wrapMode: Text.Wrap; size: 13.5; text: notes.release.summary || "" }
    Repeater {
        model: notes.groups
        delegate: Item {
            id: group
            required property var modelData
            readonly property bool warns: modelData.key === "attention"
            readonly property real pad: warns ? 12 : 0
            width: notes.width
            height: points.y + points.height + pad
            Rectangle { visible: group.warns; anchors.fill: parent; radius: Theme.r(12); color: Theme.fade(Theme.red, Theme.dark ? 0.16 : 0.10) }
            Say { id: name; x: group.pad; y: group.pad; width: notes.names || group.width - group.pad * 2; wrapMode: Text.Wrap; size: 13; strong: 620; color: group.warns ? Theme.accentText : Theme.cream; text: group.modelData.name }
            Column {
                id: points
                x: notes.names ? notes.names + 12 : group.pad
                y: notes.names ? group.pad : name.y + name.height + 4
                width: group.width - x - group.pad
                spacing: 6
                Repeater {
                    model: notes.release[group.modelData.key] || []
                    delegate: Item {
                        required property string modelData
                        width: points.width; height: point.height
                        Rectangle { y: 7; width: 4; height: 4; radius: Theme.r(2); color: group.warns ? Theme.accentText : Theme.muted }
                        Say { id: point; x: 14; width: parent.width - 14; wrapMode: Text.Wrap; size: 13; text: parent.modelData }
                    }
                }
            }
        }
    }
}
