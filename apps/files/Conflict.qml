import QtQuick
import Nakar.Parts

// Before copying or moving onto an existing file: compare both and choose replace (old one goes to trash),
// keep both, or skip; the checkbox applies to the rest. Enter keeps both and Esc cancels all.
Dialog {
    id: box
    property var list: []
    property int at: 0
    property var policy: ({})
    property var done: null
    property string dest: ""
    property bool rest: false
    readonly property var c: list[at] || ({ name: "", isDir: false, same: false, have: { size: -1, mtime: 0 }, new: { size: -1, mtime: 0 } })
    readonly property int remaining: list.length - at - 1

    function ask(conflicts, label, cb) { list = conflicts; at = 0; policy = {}; done = cb; dest = label; rest = false; popup(); }
    onChosen: act => {
        const p = Object.assign({}, policy), upto = rest ? list.length : at + 1;
        // "replace" in the same folder makes no sense: make a copy
        for (let i = at; i < upto; i++) p[list[i].src] = list[i].same && act === "replace" ? "both" : act;
        policy = p;
        if (upto < list.length) { at = upto; rest = false; return; }
        const cb = done; done = null; shown = false; cb(p);
    }
    onClosed: { const cb = done; done = null; if (cb) cb(null); }

    boxWidth: 520
    title: {
        const base = c.same ? qsTr("ALREADY IN THIS FOLDER") : c.isDir ? qsTr("FOLDER ALREADY EXISTS") : qsTr("FILE ALREADY EXISTS");
        return list.length > 1 ? qsTr("%1  ·  %2 OF %3").arg(base).arg(at + 1).arg(list.length) : base;
    }
    subtitle: c.same ? qsTr("\"%1\" is already here. You can make a copy next to it.").arg(c.name) : qsTr("\"%2\" already exists in \"%1\". What do you want to do?").arg(dest, c.name)
    enterAct: "both"
    buttons: c.same ? [{ text: qsTr("SKIP"), act: "skip" }, { text: qsTr("MAKE A COPY"), act: "both", filled: true }]
                    : [{ text: qsTr("SKIP"), act: "skip" }, { text: qsTr("REPLACE"), act: "replace" }, { text: qsTr("KEEP BOTH"), act: "both", filled: true }]
    component Side: Column {
        id: side
        property string name: ""
        property var info: ({})
        property bool newer: false
        property bool larger: false
        spacing: 3
        Text { text: side.name; color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12; font.letterSpacing: Theme.angular ? 1.5 : 0.4 }
        Text { visible: side.info.size >= 0; text: side.larger ? qsTr("%1  ·  larger").arg(Format.human(side.info.size)) : Format.human(side.info.size); color: Theme.creamA(side.larger ? 1 : 0.7); font.family: Theme.ui; font.pixelSize: 14; font.weight: side.larger ? Font.DemiBold : Font.Normal }
        Text { width: side.width; elide: Text.ElideRight; text: side.newer ? qsTr("%1  ·  newer").arg(Format.date(side.info.mtime)) : Format.date(side.info.mtime); color: Theme.creamA(side.newer ? 1 : 0.7); font.family: Theme.ui; font.pixelSize: 13; font.weight: side.newer ? Font.DemiBold : Font.Normal }
    }
    Column {
        width: parent.width; spacing: 14
        Grid {
            visible: !box.c.same
            width: parent.width; columns: width < 400 ? 1 : 2; spacing: 12
            Side { width: parent.columns === 1 ? parent.width : parent.width / 2 - 6; name: qsTr("EXISTING"); info: box.c.have; newer: box.c.have.mtime > box.c.new.mtime + 1000; larger: box.c.have.size > box.c.new.size }
            Side { width: parent.columns === 1 ? parent.width : parent.width / 2 - 6; name: qsTr("INCOMING"); info: box.c.new; newer: box.c.new.mtime > box.c.have.mtime + 1000; larger: box.c.new.size > box.c.have.size }
        }
        Check { visible: box.remaining > 0; width: parent.width; text: box.remaining === 1 ? qsTr("Apply to the other matching item") : qsTr("Apply to the other %1 matching items").arg(box.remaining); checked: box.rest; onToggled: box.rest = !box.rest }
    }
}
