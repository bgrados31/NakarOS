import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A file in icon view: large, on its card, with its name underneath on two lines.
Item {
    id: cell
    required property var app
    required property var entry
    property real size: 88
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property real writing: { const w = app.engine.writing[entry.path]; return w === undefined ? -1 : w; }
    opacity: app.clip.isCut(entry.path) ? 0.4 : 1
    Slab { anchors.fill: parent; hot: pick.hovered; picked: cell.picked; focused: cell.focused; drop: pick.dropHot }
    EntryIcon {
        id: art
        app: cell.app; entry: cell.entry; size: cell.size; open: pick.dropHot
        anchors.horizontalCenter: parent.horizontalCenter; y: 12
        opacity: cell.writing >= 0 ? 0.4 : 1
        scale: pick.hovered && !Theme.plain ? 1.03 : 1
        Behavior on scale { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
    }
    Rectangle {
        visible: cell.writing >= 0
        anchors.horizontalCenter: art.horizontalCenter; y: art.y + art.height - 10; width: art.width * 0.8; height: 6; radius: 3; color: Theme.creamA(0.14)
        Rectangle { width: Math.max(6, parent.width * cell.writing); height: 6; radius: 3; color: Theme.red; Behavior on width { NumberAnimation { duration: 240 } } }
    }
    Rectangle {
        visible: cell.app.isStarred(cell.entry.path)
        x: art.x + art.width - 16; y: art.y - 2; width: 22; height: 22; radius: 11; color: Theme.panel
        VIcon { anchors.centerIn: parent; name: "star"; size: 14; color: Theme.gold }
    }
    Say {
        anchors.top: art.bottom; anchors.topMargin: 6; x: 8; width: parent.width - 16
        horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WrapAtWordBoundaryOrAnywhere; maximumLineCount: 2
        text: cell.entry.name; size: 13; strong: cell.picked ? 620 : 520; lineHeight: 1.05
        color: cell.entry.broken ? Theme.danger : Theme.cream
    }
    Pick { id: pick; app: cell.app; entry: cell.entry; face: art }
    Tip { shown: pick.hovered && !cell.app.sel.boxing; text: [cell.entry.name, cell.entry.isDir ? "" : Format.human(cell.entry.size), Theme.phrase(Format.when(cell.entry.mtime))].filter(x => x).join("  ·  ") }
}
