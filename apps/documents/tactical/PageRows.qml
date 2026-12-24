import QtQuick
import Nakar.Parts
import ".."

// Pages as rows with thumbnail and large number; active one in teal.
ListView {
    id: rows
    required property var app
    readonly property var doc: app.doc
    readonly property int cur: app.paper ? app.paper.page : 0
    clip: true; spacing: 4; model: doc.pages; boundsBehavior: Flickable.StopAtBounds; cacheBuffer: 300; acceptedButtons: Qt.NoButton
    onCurChanged: positionViewAtIndex(cur, ListView.Contain)
    delegate: Item {
        id: row
        required property int index
        readonly property var size: rows.doc.sizes[index] || [1, 1.4]
        readonly property bool on: index === rows.cur
        readonly property int hits: (rows.doc.hitsOf[index] || []).length
        readonly property int notes: rows.doc.notes.reduce((n, x) => n + (x.page === index ? 1 : 0), 0)
        readonly property color ink: on || hits ? Theme.teal : Theme.cream
        width: rows.width; height: 72
        Rectangle { anchors.fill: parent; color: row.on ? Theme.fade(Theme.teal, 0.22) : row.hits ? Theme.fade(Theme.teal, 0.1) : Theme.creamA(mouse.containsMouse ? 0.13 : 0.08) }
        Rectangle { width: 4; height: parent.height; color: row.on ? Theme.teal : Theme.creamA(0.12) }
        Mini { app: rows.app; page: row.index; readonly property real k: Math.min(56 / row.size[0], 58 / row.size[1]); x: 12 + (56 - width) / 2; anchors.verticalCenter: parent.verticalCenter; width: row.size[0] * k; height: row.size[1] * k }
        Text { x: 82; y: 13; text: "PÁGINA"; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1 }
        Title { x: 82; y: 27; text: row.index + 1; size: 28; color: row.ink }
        Text { visible: text !== ""; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: [row.hits ? Format.plural(row.hits, "ACIERTO", "ACIERTOS") : "", row.notes ? Format.plural(row.notes, "NOTA", "NOTAS") : ""].filter(x => x).join("\n"); color: row.hits ? Theme.teal : Theme.gold; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.6 }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { rows.app.refocus(); rows.app.paper.goTo(row.index, 0, true); } }
    }
    ScrollBar { parent: rows; target: rows; anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: parent.bottom }
}
