import QtQuick
import Nakar.Parts
import "Menus.js" as Menus

// Sidebar next to the document: outline or annotations. Page thumbnails live in PageList. Shared by both faces.
Item {
    id: side
    required property var app
    readonly property var doc: app.doc
    readonly property string what: app.side                      // index | notes
    readonly property var items: what === "index" ? doc.outline : what === "notes" ? doc.notes.filter(n => n.type !== "link").slice().sort((a, b) => a.page - b.page || a.box[1] - b.box[1]) : []
    // current section: the last entry starting before the current page
    readonly property int here: { if (what !== "index" || !app.paper) return -1; let k = -1; const p = app.paper.page; doc.outline.forEach((o, i) => { if (o.page <= p) k = i; }); return k; }
    // mark color, lightened or darkened if contrast against the background is low
    function seen(c) {
        if (!c) return Theme.muted;
        const lum = x => { x = Qt.color(x); return 0.3 * x.r + 0.59 * x.g + 0.11 * x.b; };
        return Math.abs(lum(c) - lum(Theme.nav)) < 0.12 ? Theme.mix(c, Theme.cream, 0.6) : c;
    }
    readonly property var icons: ({ highlight: "marker", underline: "underline", strike: "strike", squiggly: "underline", note: "note", text: "type", ink: "pencil", image: "image", shape: "rect", stamp: "sign" })
    readonly property var names: ({ highlight: qsTr("Highlight", "noun"), underline: qsTr("Underline", "noun"), strike: qsTr("Strikethrough", "noun"), squiggly: qsTr("Underline", "noun"), note: qsTr("Note"), text: qsTr("Text"), ink: qsTr("Drawing"), image: qsTr("Image"), shape: qsTr("Shape"), stamp: qsTr("Stamp") })
    clip: true
    ListView {
        id: view
        anchors.fill: parent; model: side.items; spacing: 2; boundsBehavior: Flickable.StopAtBounds; acceptedButtons: Qt.NoButton
        delegate: Item {
            id: row
            required property var modelData
            required property int index
            readonly property bool idx: side.what === "index"
            readonly property bool on: idx ? index === side.here : side.app.paper && side.app.paper.held === modelData.id
            width: view.width; height: words.height + 16
            Rectangle { anchors.fill: parent; radius: Theme.angular ? 0 : 12; color: row.on ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.15) : Theme.creamA(mouse.containsMouse ? 0.06 : 0) }
            VIcon { visible: !row.idx; x: 10; y: 9; name: side.icons[row.modelData.type] || "note"; size: 17; color: side.seen(row.modelData.color) }
            Column {
                id: words
                x: row.idx ? 12 + 14 * Math.min(4, row.modelData.d || 0) : 36; y: 8; width: parent.width - x - (row.idx ? 44 : 12); spacing: 1
                Text { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: row.idx ? 2 : 4; elide: Text.ElideRight; textFormat: Text.PlainText; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: row.idx && !row.modelData.d ? 650 : 480; text: row.idx ? row.modelData.t : row.modelData.text || side.names[row.modelData.type] || qsTr("Annotation") }
                Text { visible: !row.idx; width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; text: row.idx ? "" : [qsTr("Page %1").arg(row.modelData.page + 1), row.modelData.author].filter(x => x).join("  ·  ") }
            }
            Text { visible: row.idx; anchors.right: parent.right; anchors.rightMargin: 12; y: 8; text: row.idx ? row.modelData.page + 1 : ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
            MouseArea {
                id: mouse
                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
                onClicked: ev => {
                    const m = row.modelData, p = side.app.paper;
                    side.app.refocus();
                    if (row.idx) return p.goTo(m.page, m.y || 0, true);
                    p.held = m.id; p.reveal(m.page, m.box);
                    if (ev.button === Qt.RightButton) { const at = mapToItem(null, ev.x, ev.y); side.app.menu.openAt(at.x, at.y, Menus.page(side.app, null, { note: m })); }
                }
                onDoubleClicked: if (!row.idx) side.app.draw.edit(row.modelData)
            }
        }
    }
    Text {
        visible: !side.items.length; anchors.centerIn: parent; width: parent.width - 40; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
        text: side.what === "index" ? qsTr("This document has no table of contents") : side.doc.canEdit ? qsTr("No notes yet. Select text to highlight it, or press A to annotate") : qsTr("No notes")
    }
    ScrollBar { target: view; anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: parent.bottom }
}
