// Recently copied items. Type to search; Enter or a click pastes where you were typing.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var nakar
    readonly property var p: nakar.system.clipboard
    property int row: 0
    readonly property var found: { const q = Format.fold(field.text.trim()); return p.entries.filter(e => !q || Format.fold(e.preview || "").includes(q)).sort((a, b) => b.starred - a.starred || b.ts - a.ts) }
    onFoundChanged: row = Math.max(0, Math.min(row, found.length - 1))
    spacing: 12
    Segments {
        width: parent.width; even: true; pad: 12
        current: "clipboard"
        options: [{ id: "clipboard", label: qsTr("Clipboard") }, { id: "emojis", label: qsTr("Emoji and symbols") }]
        onPicked: id => { if (id === "emojis") root.nakar.show("emojis") }
    }
    Item {
        width: parent.width; height: 42
        TextField {
            id: field
            width: parent.width - (empty.visible ? empty.width + 8 : 0); icon: "search"; hint: qsTr("Search clipboard history")
            Component.onCompleted: input.forceActiveFocus()
            onAccepted: if (root.found.length) root.nakar.paste(root.found[root.row].id)
            onCancelled: root.nakar.panel = ""
            input.onTextChanged: root.row = 0
            input.Keys.onUpPressed: { root.row = Math.max(0, root.row - 1); list.positionViewAtIndex(root.row, ListView.Contain) }
            input.Keys.onDownPressed: { root.row = Math.min(root.found.length - 1, root.row + 1); list.positionViewAtIndex(root.row, ListView.Contain) }
        }
        RoundButton { id: empty; visible: root.p.entries.some(e => !e.starred); anchors { right: parent.right; verticalCenter: parent.verticalCenter } label: qsTr("Clear"); tip: qsTr("Clears everything except pinned items"); onClicked: root.p.clear() }
    }
    ListView {
        id: list
        width: parent.width; height: Math.min(contentHeight, 440); visible: count > 0
        clip: true; spacing: 2; boundsBehavior: Flickable.StopAtBounds
        model: root.found
        delegate: Item {
            id: one
            required property var modelData
            required property int index
            readonly property bool photo: modelData.kind === "image" && !!modelData.thumb
            width: list.width; height: photo ? 84 : Math.min(62, text.implicitHeight + 22)
            Rectangle { anchors.fill: parent; radius: 18; color: one.index === root.row ? Theme.fade(Theme.red, .16) : Theme.fade(Theme.panel, zone.containsMouse ? .6 : 0) }
            RoundImage { visible: one.photo; x: 10; y: 8; width: Math.min(200, 68 * (one.modelData.thumbW || 1) / (one.modelData.thumbH || 1)); height: 68; radius: 12; source: one.photo ? Format.url(one.modelData.thumb) : "" }
            Say { id: text; visible: !one.photo; x: 14; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 96; wrapMode: Text.Wrap; maximumLineCount: 2; text: one.modelData.kind === "text" ? one.modelData.preview.trim() : qsTr("File · %1").arg(Format.human(one.modelData.size)) }
            MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.paste(one.modelData.id) }
            Row {
                anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                RoundButton { size: 32; icon: "pin"; on: one.modelData.starred; tip: one.modelData.starred ? qsTr("Unpin") : qsTr("Pin to top"); onClicked: root.p.star(one.modelData.id, !one.modelData.starred) }
                RoundButton { size: 32; icon: "close"; tip: qsTr("Remove"); onClicked: root.p.remove(one.modelData.id) }
            }
        }
    }
    Item { visible: !list.visible; width: parent.width; height: 110; Say { anchors.centerIn: parent; quiet: true; text: field.text ? qsTr("No matches") : qsTr("Items you copy will appear here") } }
}
