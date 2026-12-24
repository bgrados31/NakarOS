import QtQuick
import Nakar.Parts

// A file as a list row: icon, name, and whichever columns fit (`cols`, from Page).
Item {
    id: row
    required property var app
    required property var entry
    required property var cols
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property real writing: { const w = app.engine.writing[entry.path]; return w === undefined ? -1 : w; }
    // if not in the open folder, where it is
    readonly property string away: {
        const d = Format.parent(entry.path);
        return app.inTrash || app.inVirtual ? entry.meta : d === app.dir ? "" : d.slice(app.dir === "/" ? 1 : app.dir.length + 1);
    }
    opacity: app.clip.isCut(entry.path) ? 0.4 : writing >= 0 ? 0.45 : 1
    component Cell: Text {
        anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight
        color: Theme.muted; font.family: Theme.cond; font.pixelSize: 14
    }
    Rectangle {
        anchors.fill: parent; radius: Math.min(Theme.radius, 6)
        color: pick.dropHot ? Theme.fade(Theme.red, 0.2) : row.picked ? Theme.angular ? Theme.creamA(0.14) : Theme.fade(Theme.red, 0.18) : pick.hovered ? Theme.creamA(0.08) : row.entry.fi % 2 ? "transparent" : Theme.creamA(0.025)
        border.width: row.focused && !row.picked ? 1 : 0; border.color: Theme.creamA(0.35)
    }
    Rectangle { visible: Theme.angular && (row.picked || pick.dropHot); width: 3; height: parent.height; color: Theme.red }
    VIcon { x: 14; anchors.verticalCenter: parent.verticalCenter; name: row.entry.icon; size: Math.min(18, row.height * 0.5); color: row.entry.broken ? Theme.danger : Kinds.tint(row.entry.cat, row.entry.suffix) }
    VIcon { visible: row.app.isStarred(row.entry.path); x: 27; y: 3; name: "star"; size: 10; color: Theme.gold }
    Text {
        id: name
        x: row.cols.nameX; width: row.cols.nameW; anchors.verticalCenter: parent.verticalCenter
        text: row.entry.name; elide: Text.ElideMiddle
        color: row.picked || pick.hovered ? Theme.cream : Theme.creamA(0.88); font.family: Theme.ui; font.pixelSize: 14
        Cell { visible: row.away !== "" && x + 40 < parent.width; x: name.paintedWidth + 10; width: Math.min(implicitWidth, parent.width - x); font.pixelSize: 13; text: row.away }
    }
    Cell { visible: row.cols.size; x: row.cols.sizeX; width: row.cols.sizeW; horizontalAlignment: Text.AlignRight; text: row.entry.isDir ? "" : Format.human(row.entry.size) }
    Cell { visible: row.cols.date; x: row.cols.dateX; width: row.cols.dateW; text: Format.date(row.entry.mtime) }
    Cell {
        visible: row.cols.type; x: row.cols.typeX; width: row.cols.typeW
        readonly property string kind: { const k = row.entry.broken ? qsTr("Broken link") : Kinds.info[row.entry.cat].one; return k[0] + k.slice(1).toLowerCase(); }
        text: row.entry.suffix && row.entry.suffix.length <= 5 ? kind + "  ·  " + row.entry.suffix.toUpperCase() : kind
    }
    Pick { id: pick; app: row.app; entry: row.entry; face: row }
}
