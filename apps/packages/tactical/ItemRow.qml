import QtQuick
import Nakar.Parts
import Nakar.Files

// One archive item as a list row: tier-colored icon, name and columns, teal selection bar and diamond.
Item {
    id: row
    required property var app
    required property var entry
    required property var cols
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property bool lit: pick.hovered || mark.containsMouse
    readonly property color tier: ({ dir: "#009587", image: "#d1548d", video: "#f5955b", audio: "#5a9fe2", doc: "#5a9fe2", code: "#fad663", archive: "#fad663", app: "#f5955b" })[entry.cat] || "#7d8792"
    readonly property string away: {
        const d = Format.parent(entry.path);
        return app.mode === "home" ? entry.meta : d === app.dir ? "" : d.slice(app.dir === "/" ? 1 : app.dir.length + 1);
    }
    component Cell: Text {
        anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight
        color: Theme.muted; font.family: Theme.cond; font.pixelSize: 14
    }
    Rectangle {
        anchors.fill: parent
        color: pick.dropHot ? Theme.fade(Theme.teal, 0.16) : row.picked ? Theme.fade(Theme.teal, 0.12) : row.lit ? Theme.creamA(0.08) : row.entry.fi % 2 ? "transparent" : Theme.creamA(0.025)
        border.width: row.focused && !row.picked ? 1 : 0; border.color: Theme.creamA(0.35)
    }
    Rectangle { visible: row.picked || pick.dropHot; width: 3; height: parent.height; color: Theme.teal }
    VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: row.entry.icon; size: Math.min(18, row.height * 0.5); color: row.tier }
    VIcon { visible: !!row.entry.locked; x: 26; y: 3; name: "lock"; size: 10; color: Theme.violet }
    Text {
        id: name
        x: row.cols.nameX; width: Math.max(40, row.cols.nameW); anchors.verticalCenter: parent.verticalCenter
        text: row.entry.name; elide: Text.ElideMiddle
        color: row.picked || row.lit ? Theme.white : Theme.creamA(0.88); font.family: Theme.ui; font.pixelSize: 14
        Cell { visible: row.away !== "" && x + 40 < parent.width; x: name.paintedWidth + 10; width: Math.min(implicitWidth, parent.width - x); font.pixelSize: 13; text: row.away }
    }
    Cell { visible: row.cols.size; x: row.cols.sizeX; width: row.cols.sizeW; horizontalAlignment: Text.AlignRight; text: row.entry.isDir ? (row.entry.bytes ? Format.human(row.entry.bytes) : "") : Format.human(row.entry.size) }
    Cell { visible: row.cols.date; x: row.cols.dateX; width: row.cols.dateW; text: Format.date(row.entry.mtime) }
    Cell {
        visible: row.cols.type; x: row.cols.typeX; width: row.cols.typeW
        color: row.tier; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.6
        text: Kinds.info[row.entry.cat].one + (row.entry.suffix && row.entry.suffix.length <= 5 ? "  ·  " + row.entry.suffix.toUpperCase() : "")
    }
    Pick { id: pick; app: row.app; entry: row.entry; face: row }
    Rectangle {
        id: markRect
        visible: row.app.mode === "open" || (row.app.mode === "make" && (row.picked || row.lit))
        anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
        width: 10; height: 10; rotation: 45
        color: row.picked ? Theme.teal : mark.containsMouse ? Theme.fade(Theme.teal, 0.3) : "transparent"
        border.width: 1.5; border.color: row.picked || mark.containsMouse ? Theme.teal : Theme.creamA(0.45)
        Behavior on color { ColorAnimation { duration: 120 } }
    }
    MouseArea { id: mark; visible: markRect.visible; anchors.right: parent.right; width: 32; height: parent.height; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { row.app.sel.toggle(row.entry.path); row.app.refocus(); } }
}
