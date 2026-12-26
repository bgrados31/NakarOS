// One choice among many, in place: closed, it shows the chosen one; open, it grows downwards with a search box and the list.
// `rows`: { id, name, detail, mark, group }. The arrows, Enter, and Esc work.
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import "Search.js" as Search

Item {
    id: drop
    property var rows: []
    property string current: ""
    property string hint: ""
    property bool open: false
    property real room: 400              // how tall it may be when open
    signal picked(string id)
    readonly property var chosen: rows.find(r => r.id === current) || null
    readonly property var found: Search.find(rows, box.text)
    function toggle() { open = !open; if (open) { box.text = ""; list.currentIndex = Math.max(0, rows.findIndex(r => r.id === current)); list.positionViewAtIndex(list.currentIndex, ListView.Center); box.focusAll(); } else forceActiveFocus(); }
    function take(i) { if (found[i]) { const id = found[i].id; open = false; forceActiveFocus(); picked(id); } }
    height: open ? room : 80
    activeFocusOnTab: true
    Accessible.role: Accessible.ComboBox; Accessible.name: chosen ? chosen.name : ""
    Keys.onSpacePressed: toggle()
    Keys.onDownPressed: if (!open) toggle()
    Behavior on height { enabled: !Theme.plain; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
    clip: true
    Slab { anchors.fill: parent; hot: head.containsMouse && !drop.open; focused: drop.activeFocus }
    Item {
        width: parent.width; height: 80
        Rectangle { x: 16; anchors.verticalCenter: parent.verticalCenter; width: 48; height: 48; radius: 16; color: Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.16); Say { anchors.centerIn: parent; title: true; size: 18; color: Theme.accentText; text: drop.chosen ? drop.chosen.mark : "" } }
        Column {
            x: 80; width: parent.width - 80 - 56; anchors.verticalCenter: parent.verticalCenter; spacing: 1
            Say { width: parent.width; size: 17; strong: 660; text: drop.chosen ? drop.chosen.name : drop.hint }
            Say { visible: text !== ""; width: parent.width; quiet: true; size: 13; text: drop.chosen ? drop.chosen.detail : "" }
        }
        VIcon { anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter } name: "chev"; size: 18; color: Theme.muted; rotation: drop.open ? 180 : 0; Behavior on rotation { enabled: !Theme.plain; NumberAnimation { duration: 200 } } }
        MouseArea { id: head; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: drop.toggle() }
    }
    TextField {
        id: box
        visible: drop.height > 140
        x: 16; y: 80; width: parent.width - 32; icon: "search"; hint: drop.hint
        onTextChanged: list.currentIndex = 0
        onAccepted: drop.take(list.currentIndex)
        onCancelled: drop.toggle()
        Keys.onDownPressed: list.incrementCurrentIndex()
        Keys.onUpPressed: list.decrementCurrentIndex()
    }
    ListView {
        id: list
        visible: box.visible
        x: 8; y: 134; width: parent.width - 16; height: Math.max(0, parent.height - y - 8); clip: true; boundsBehavior: Flickable.StopAtBounds
        model: drop.found; highlightMoveDuration: 0
        delegate: Item {
            id: one
            required property var modelData
            required property int index
            readonly property bool heads: !!modelData.group && (index === 0 || (drop.found[index - 1] || {}).group !== modelData.group)
            readonly property bool on: modelData.id === drop.current
            width: ListView.view.width; height: (heads ? 32 : 0) + 44
            Say { visible: one.heads; x: 12; height: 32; verticalAlignment: Text.AlignVCenter; quiet: true; size: 12; strong: 640; text: one.modelData.group || "" }
            Item {
                y: one.heads ? 32 : 0; width: parent.width - 12; height: 44
                Rectangle { anchors.fill: parent; radius: 14; color: one.on ? Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18) : Theme.creamA(over.containsMouse || one.ListView.isCurrentItem ? 0.07 : 0) }
                Say { id: said; x: 12; width: Math.min(implicitWidth, parent.width * 0.6); anchors.verticalCenter: parent.verticalCenter; strong: 580; text: one.modelData.name }
                Say { anchors { left: said.right; leftMargin: 12; right: tick.left; rightMargin: 8; verticalCenter: parent.verticalCenter } horizontalAlignment: Text.AlignRight; quiet: true; size: 13; text: one.modelData.more || "" }
                VIcon { id: tick; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } name: "check"; size: 16; color: Theme.accentText; opacity: one.on ? 1 : 0 }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: drop.take(one.index) }
            }
        }
    }
    ScrollBar { visible: box.visible; target: list; anchors { right: parent.right; rightMargin: 4; top: list.top; bottom: list.bottom } }
    Say { visible: box.visible && !drop.found.length; x: 28; y: 150; quiet: true; text: qsTr("Nothing with that name") }
}
