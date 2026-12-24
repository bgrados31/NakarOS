// A long list to choose from, with a search box: cities, countries, keyboards. `rows`: { id, name, detail }.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Dialog {
    id: picker
    property var rows: []
    property string current: ""
    property string hint: ""
    signal picked(string id)
    readonly property var found: {
        const t = plain(box.text).split(" ").filter(w => w);
        if (!t.length) return rows;
        // First what is called like that, then what is in a place called like that
        const rank = r => { const n = " " + plain(r.name); return t.every(w => n.includes(" " + w)) ? 0 : t.every(w => n.includes(w)) ? 1 : 2; };
        return rows.filter(r => { const all = plain(r.name + " " + r.detail + " " + (r.more || "")); return t.every(w => all.includes(w)); }).map((r, i) => [rank(r), i, r]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(x => x[2]);
    }
    function plain(s) { return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(); }
    function open(title, hint, rows, current) {
        picker.title = title; picker.hint = hint; picker.rows = rows; picker.current = current; box.text = "";
        shown = true; box.focusAll();
        list.currentIndex = Math.max(0, rows.findIndex(r => r.id === current)); list.positionViewAtIndex(list.currentIndex, ListView.Center);
    }
    function take(i) { if (found[i]) { const id = found[i].id; close(); picked(id); } }
    boxWidth: 520
    buttons: [{ text: qsTr("CANCEL"), act: "no" }]
    onChosen: close()
    Column {
        width: parent.width; spacing: 12
        TextField {
            id: box
            width: parent.width; icon: "search"; hint: picker.hint
            onTextChanged: list.currentIndex = 0
            onAccepted: picker.take(list.currentIndex)
            onCancelled: picker.close()
            Keys.onDownPressed: list.incrementCurrentIndex()
            Keys.onUpPressed: list.decrementCurrentIndex()
        }
        Item {
            width: parent.width; height: Math.max(144, Math.min(336, picker.height - 300))
            ListView {
                id: list
                anchors.fill: parent; clip: true; boundsBehavior: Flickable.StopAtBounds
                model: picker.found; highlightMoveDuration: 0
                delegate: Item {
                    id: one
                    required property var modelData
                    required property int index
                    width: ListView.view.width; height: 48
                    Rectangle { anchors { fill: parent; rightMargin: 12 } radius: 14; color: one.modelData.id === picker.current ? Theme.fade(Theme.red, Theme.dark ? 0.26 : 0.18) : Theme.creamA(over.containsMouse || one.ListView.isCurrentItem ? 0.07 : 0) }
                    Say { id: said; x: 12; width: Math.min(implicitWidth, parent.width * 0.6); anchors.verticalCenter: parent.verticalCenter; strong: 580; text: one.modelData.name }
                    Say { anchors { left: said.right; leftMargin: 12; right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } horizontalAlignment: Text.AlignRight; quiet: true; size: 13; text: one.modelData.detail }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: picker.take(one.index) }
                }
            }
            ScrollBar { target: list; anchors { right: parent.right; top: parent.top; bottom: parent.bottom } }
            Note { visible: !picker.found.length; text: qsTr("Nothing with that name") }
        }
    }
}
