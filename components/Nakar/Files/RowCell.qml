import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A file as a row: in list view, with the columns that fit (`cols`); in column view, just the name.
Item {
    id: row
    required property var app
    required property var entry
    property var cols: null
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property real writing: { const w = app.engine.writing[entry.path]; return w === undefined ? -1 : w; }
    // if not in the open folder, where it is
    readonly property string away: {
        const d = Format.parent(entry.path);
        return app.inTrash || app.inVirtual ? entry.meta : d === app.dir ? "" : d.slice(app.dir === "/" ? 1 : app.dir.length + 1);
    }
    opacity: app.clip.isCut(entry.path) ? 0.4 : writing >= 0 ? 0.5 : 1
    Rectangle {
        anchors.fill: parent; anchors.topMargin: 1; anchors.bottomMargin: 1; radius: 12
        color: pick.dropHot ? Theme.fade(Theme.red, 0.25) : row.picked ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.15) : Theme.creamA(pick.hovered ? 0.06 : 0)
        border.width: row.focused && !row.picked ? 1.5 : 0; border.color: Theme.fade(Theme.red, 0.4)
    }
    EntryIcon { id: art; app: row.app; entry: row.entry; x: row.cols ? 10 : 8; anchors.verticalCenter: parent.verticalCenter; size: row.cols ? Math.min(34, row.height - 8) : 24; open: pick.dropHot }
    Row {
        id: name
        x: art.x + art.width + (row.cols ? 12 : 8); width: (row.cols ? row.cols.nameX + row.cols.nameW : row.width - (row.entry.isDir ? 34 : 12)) - x; anchors.verticalCenter: parent.verticalCenter; spacing: 10
        Say { id: word; width: Math.min(implicitWidth, parent.width); text: row.entry.name; elide: Text.ElideMiddle; strong: row.picked ? 620 : 530; color: row.entry.broken ? Theme.danger : Theme.cream }
        VIcon { id: star; visible: row.app.isStarred(row.entry.path); anchors.verticalCenter: parent.verticalCenter; name: "star"; size: 13; color: Theme.gold }
        Say { visible: row.away !== "" && width > 50; anchors.verticalCenter: parent.verticalCenter; width: Math.max(0, Math.min(implicitWidth, name.width - word.width - (star.visible ? 33 : 10))); quiet: true; size: 12.5; text: row.away }
    }
    component Cell: Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13 }
    Cell { visible: !!row.cols && row.cols.date; x: row.cols ? row.cols.dateX : 0; width: row.cols ? row.cols.dateW : 0; text: Theme.phrase(Format.when(row.entry.mtime)) }
    Cell {
        visible: !!row.cols && row.cols.type; x: row.cols ? row.cols.typeX : 0; width: row.cols ? row.cols.typeW : 0
        readonly property string kind: Theme.phrase(row.entry.broken ? qsTr("Broken link") : Kinds.info[row.entry.cat].one)
        text: row.entry.suffix && row.entry.suffix.length <= 5 ? kind + "  ·  " + row.entry.suffix.toUpperCase() : kind
    }
    Cell { visible: !!row.cols && row.cols.size; x: row.cols ? row.cols.sizeX : 0; width: row.cols ? row.cols.sizeW : 0; horizontalAlignment: Text.AlignRight; text: row.entry.isDir ? "" : Format.human(row.entry.size) }
    VIcon { visible: !row.cols && row.entry.isDir; anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; name: "chev"; rotation: -90; size: 15; color: Theme.muted }
    Pick { id: pick; app: row.app; entry: row.entry; face: art }
}
