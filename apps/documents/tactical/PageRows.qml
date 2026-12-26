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
        readonly property color green: Theme.mix(Theme.nav, Theme.teal, 0.2)
        readonly property color slate: Theme.mix(Theme.nav, Theme.white, 0.12)
        readonly property color ink: on || hits ? Theme.teal : Theme.cream
        width: rows.width; height: 76
        Rectangle { anchors.fill: parent; gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: row.on || row.hits ? Theme.fade(row.green, row.on ? 1 : 0.7) : Theme.mix(row.slate, Theme.white, mouse.containsMouse ? 0.06 : 0) }
            GradientStop { position: 1; color: row.on || row.hits ? Theme.fade(row.green, row.on ? 0.55 : 0.3) : Theme.fade(row.slate, 0.55) }
        } }
        Rectangle { width: 4; height: parent.height; color: row.on ? Theme.teal : Theme.creamA(0.12) }
        Mini { app: rows.app; page: row.index; readonly property real k: Math.min(84 / row.size[0], 64 / row.size[1]); id: mini; x: 12; anchors.verticalCenter: parent.verticalCenter; width: row.size[0] * k; height: row.size[1] * k }
        Text { x: mini.x + mini.width + 16; y: 14; text: qsTr("Page").toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1 }
        Title { x: mini.x + mini.width + 16; y: 29; text: row.index + 1; size: 30; color: row.ink }
        Text { visible: text !== ""; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: [row.hits ? Format.plural(row.hits, qsTr("match"), qsTr("matches")).toUpperCase() : "", row.notes ? Format.plural(row.notes, qsTr("note"), qsTr("notes")).toUpperCase() : ""].filter(x => x).join("\n"); color: row.hits ? Theme.teal : Theme.gold; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.6 }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { rows.app.refocus(); rows.app.paper.goTo(row.index, 0, true); } }
    }
    ScrollBar { parent: rows; target: rows; anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: parent.bottom }
}
