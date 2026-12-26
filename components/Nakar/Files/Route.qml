import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Path bar: each folder is clickable and accepts files. Click the empty space, or Ctrl+L, to type it. Below, the item count.
Item {
    id: line
    required property var app
    property real room: 300
    property bool editable: true             // editable
    property bool editing: false
    readonly property int hidden: {                 // the leading folders that do not fit collapse into "…"
        let w = 0, i = reps.count - 1;
        void app.crumbs;
        for (; i >= 0; i--) { const it = reps.itemAt(i); w += it ? it.natural : 0; if (w > room - 24 && i < reps.count - 1) return i + 1; }
        return 0;
    }
    function edit() { input.text = app.inVirtual ? app.homeDir : app.dir; editing = true; input.forceActiveFocus(); input.selectAll(); }
    function stop() { if (editing) { editing = false; app.refocus(); } }
    width: editing ? room : Math.min(room, Math.max(90, Math.max(way.implicitWidth, more.implicitWidth + 12) + 12)); height: 36
    MouseArea { anchors.fill: parent; enabled: line.editable; cursorShape: Qt.IBeamCursor; onClicked: line.edit() }
    Row {
        id: way
        visible: !line.editing
        y: more.visible ? 0 : 6
        VIcon { visible: line.hidden > 0; anchors.verticalCenter: parent.verticalCenter; name: "more"; size: 16; color: Theme.muted }
        Repeater {
            id: reps
            model: line.app.crumbs
            Row {
                id: seg
                required property var modelData
                required property int index
                readonly property bool last: index === line.app.crumbs.length - 1
                readonly property real natural: word.implicitWidth + 12 + (index ? 14 : 0)
                visible: index >= line.hidden
                VIcon { visible: seg.index > 0; width: 14; anchors.verticalCenter: parent.verticalCenter; name: "chev"; rotation: -90; size: 12; color: Theme.muted }
                Item {
                    width: Math.min(word.implicitWidth + 12, line.room - 20); height: 22
                    Rectangle { anchors.fill: parent; radius: 9; color: spot.containsDrag ? Theme.fade(Theme.red, 0.3) : Theme.creamA(mouse.containsMouse && !seg.last ? 0.1 : 0) }
                    Say { id: word; x: 6; width: parent.width - 12; anchors.verticalCenter: parent.verticalCenter; text: seg.modelData.label; title: seg.last; size: seg.last ? 15 : 14; quiet: !seg.last }
                    MouseArea { id: mouse; anchors.fill: parent; enabled: !seg.last; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: line.app.navigate(seg.modelData.path) }
                    DropSpot { id: spot; anchors.fill: parent; app: line.app; path: seg.modelData.path; enabled: !seg.last; onWaited: line.app.navigate(path) }
                }
            }
        }
    }
    Say { id: more; visible: !line.editing && text !== ""; x: 6; y: 20; width: line.width - 8; quiet: true; size: 11.5; text: line.app.inStart ? "" : line.app.statusText }
    Rectangle {
        visible: line.editing
        anchors.fill: parent; radius: 18; color: Theme.creamA(0.08); border.width: 1.5; border.color: Theme.fade(Theme.red, 0.7)
        HoverHandler { cursorShape: Qt.IBeamCursor }
        TapHandler { onTapped: input.forceActiveFocus() }
        TextInput {
            id: input
            anchors.left: parent.left; anchors.right: parent.right; anchors.margins: 14; anchors.verticalCenter: parent.verticalCenter
            clip: true; selectByMouse: true; color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font.family: Theme.ui; font.pixelSize: 14; font.weight: 540
            onAccepted: { line.editing = false; line.app.openPath(text); }
            Keys.onEscapePressed: line.stop()
            onActiveFocusChanged: if (!activeFocus) line.editing = false
        }
    }
}
