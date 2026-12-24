import QtQuick
import Nakar.Parts

// Next to selected text or a mark: available actions. Handles placement and items; each face draws `acts`
// ({ icon, name, act, danger }) and the color `dots`.
Item {
    id: bar
    required property var app
    required property Item paper
    readonly property var note: paper.heldNote
    readonly property var at: app.showing || app.tool.name || (app.draw && app.draw.writing) || paper.shift ? null : note && paper.heldRect ? paper.heldRect : paper.hasSel ? paper.selRect : null
    readonly property bool can: app.doc.canEdit
    readonly property bool above: !!at && at.y - height - 12 > paper.headroom
    readonly property var dots: !can || (note && ["image", "stamp"].indexOf(note.type) >= 0) ? [] : app.tool.colors.slice(0, 4).concat(note ? app.tool.colors.slice(5, 6) : [])
    readonly property var acts: (note ? [
        can && ["note", "text"].indexOf(note.type) >= 0 && { icon: "rename", name: qsTr("Edit note"), act: "edit" }, note.text && { icon: "copy", name: qsTr("Copy text"), act: "copy" }, can && { icon: "trash", name: qsTr("Remove  ·  Del"), act: "remove", danger: true }
    ] : [
        can && { icon: "underline", name: qsTr("Underline"), act: "mark:under" }, can && { icon: "strike", name: qsTr("Strikethrough"), act: "mark:strike" }, can && { icon: "note", name: qsTr("Add a note"), act: "noteHere" },
        { icon: "copy", name: qsTr("Copy  ·  Ctrl+C"), act: "copy" }, { icon: "search", name: qsTr("Search online"), act: "search" }
    ]).filter(a => a)
    function paint(c) { if (note) app.actions.act("color:" + c); else app.draw.mark("mark", c); }
    visible: !!at
    x: at ? Math.max(8, Math.min(paper.width - width - 8, at.x + at.width / 2 - width / 2)) : 0
    y: at ? above ? at.y - height - 10 : Math.min(paper.height - height - paper.footroom, at.y + at.height + 10) : 0
    MouseArea { anchors.fill: parent }
}
