// One among many, by writing: closed it says which one is chosen; the list opens right below. `rows`: { id, name, detail, more, group }.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "Search.js" as Search

Item {
    id: seek
    property var rows: []
    property string current: ""
    property string hint: ""
    property real room: 360              // how tall the list may be
    property bool open: false
    readonly property var chosen: rows.find(r => r.id === current) || null
    readonly property var found: open ? Search.find(rows, box.text) : []
    signal picked(string id)
    signal looked(string id)             // the one under the pointer or the arrows
    function shut() { open = false; box.text = ""; box.input.focus = false; }
    function take(i) { if (found[i]) { const id = found[i].id; shut(); picked(id); } }
    height: 52; z: open ? 20 : 0
    MouseArea { visible: seek.open; x: -3000; y: -3000; width: 6000; height: 6000; onClicked: seek.shut(); onWheel: w => w.accepted = true }
    Field {
        id: box
        width: parent.width; icon: "search"; name: seek.hint
        hint: seek.open ? seek.hint : seek.chosen ? seek.chosen.name + (seek.chosen.short ? ", " + seek.chosen.short : "") : seek.hint
        input.onActiveFocusChanged: if (input.activeFocus && !seek.open) { seek.open = true; list.currentIndex = Math.max(0, seek.rows.findIndex(r => r.id === seek.current)); list.positionViewAtIndex(list.currentIndex, ListView.Center); }
        onTyped: list.currentIndex = 0
        onAccepted: seek.take(list.currentIndex)
        onCancelled: seek.shut()
        input.Keys.onDownPressed: { list.incrementCurrentIndex(); seek.looked(seek.found[list.currentIndex].id); }
        input.Keys.onUpPressed: { list.decrementCurrentIndex(); seek.looked(seek.found[list.currentIndex].id); }
    }
    Rectangle {
        id: panel
        visible: opacity > 0
        y: 60 - (1 - opacity) * 8; width: parent.width; height: Math.min(seek.room, Math.max(60, list.contentHeight + 16)); radius: 24; color: Ink.panel; border { width: 1; color: Ink.line }
        opacity: seek.open ? 1 : 0
        Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 160 } }
        Roll {
            id: list
            anchors { fill: parent; margins: 8 }
            model: seek.found
            delegate: Item {
                id: one
                required property var modelData
                required property int index
                readonly property bool heads: !!modelData.group && (index === 0 || (seek.found[index - 1] || {}).group !== modelData.group)
                width: ListView.view.width - 10; height: (heads ? 32 : 0) + 44
                Line { visible: one.heads; x: 14; height: 32; verticalAlignment: Text.AlignVCenter; quiet: true; size: 13; strong: 640; text: one.modelData.group || "" }
                Tap {
                    y: one.heads ? 32 : 0; width: parent.width; height: 44; radius: 15; bare: true; name: one.modelData.name; activeFocusOnTab: false
                    color: one.modelData.id === seek.current ? "#33bee8e8" : hot || one.ListView.isCurrentItem ? "#21bee8e8" : "transparent"
                    onClicked: seek.take(one.index); onEntered: seek.looked(one.modelData.id)
                    Line { id: said; x: 14; width: Math.min(implicitWidth, parent.width - 28 - Math.min(more.implicitWidth, 110) - 10); anchors.verticalCenter: parent.verticalCenter; strong: 600; text: one.modelData.name }
                    Line { id: more; anchors { left: said.right; leftMargin: 10; right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } horizontalAlignment: Text.AlignRight; quiet: true; size: 14; text: one.modelData.detail || "" }
                }
            }
        }
        Line { visible: seek.open && !seek.found.length; x: 24; anchors.verticalCenter: parent.verticalCenter; quiet: true; text: qsTr("Nothing with that name") }
    }
}
