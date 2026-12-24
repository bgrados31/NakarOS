import QtQuick
import Nakar.Parts

// Batch rename: number them (# marks the number position), find and replace text, or add text. Extensions stay intact.
// Preview shows the result for each; collisions appear in red and block continuing.
Dialog {
    id: box
    required property var app
    property var items: []
    property string mode: "number"
    property bool exact: false
    readonly property var fields: ({ number: base, replace: find, add: before })

    function ext(e) { const i = e.name.lastIndexOf("."); return e.isDir || i <= 0 ? "" : e.name.slice(i); }
    function stem(e) { return e.name.slice(0, e.name.length - ext(e).length); }
    function open(sel) {
        items = sel; mode = "number";
        // default to the common prefix without trailing digits: "IMG_2041" -> "IMG"
        const stems = sel.map(stem), bare = t => t.replace(/[\s_\-.(]*\d*\)?$/, "").replace(/[\s_\-.(]+$/, "");
        let same = stems[0];
        stems.forEach(s => { let i = 0; while (i < same.length && same[i] === s[i]) i++; same = same.slice(0, i); });
        base.text = bare(same).length >= 2 ? bare(same) : bare(stems[0]) || stems[0];
        from.text = "1";
        [find, by, before, after].forEach(f => f.text = "");
        shown = true;
        base.focusAll();
    }
    readonly property var plan: {
        if (!shown) return [];
        const n0 = parseInt(from.text) || 0, digits = String(n0 + items.length - 1).length;
        const re = find.text ? new RegExp(find.text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), exact ? "g" : "gi") : null;
        const out = items.map((e, i) => {
            const num = String(n0 + i).padStart(digits, "0");
            const s = mode === "number" ? (base.text.indexOf("#") >= 0 ? base.text.replace(/#+/g, num) : (base.text ? base.text + " " : "") + num)
                    : mode === "add" ? before.text + stem(e) + after.text : re ? stem(e).replace(re, () => by.text) : stem(e);
            return { e: e, stem: s.trim(), name: s.trim() + ext(e) };
        });
        const mine = {}, seen = {};
        items.forEach(e => mine[e.path] = true);
        out.forEach(o => {
            const to = Format.parent(o.e.path) + "/" + o.name;
            o.same = o.name === o.e.name;
            o.clash = !o.stem || o.name.indexOf("/") >= 0 || !!seen[to] || (!!app.sel.byPath[to] && !mine[to]);
            seen[to] = true;
        });
        return out;
    }
    readonly property int clashes: plan.filter(o => o.clash).length
    readonly property int changes: plan.filter(o => !o.same).length

    title: qsTr("RENAME %1 ITEMS").arg(items.length)
    boxWidth: 620
    accept: qsTr("RENAME %1").arg(changes)
    canAccept: !clashes && changes > 0
    error: clashes ? Format.plural(clashes, qsTr("1 name clashes: duplicate or already in folder"), qsTr("%1 names clash: duplicate or already in folder")) : ""
    onAccepted: { const p = plan.filter(o => !o.same).map(o => [o.e.path, o.name]); shown = false; app.actions.renameMany(p); }

    component Field: Column {
        id: field
        property string name: ""
        property alias text: input.text
        property alias input: input.input
        function focusAll() { input.focusAll(); }
        spacing: 5
        Text { width: field.width; elide: Text.ElideRight; text: field.name; color: Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12; font.letterSpacing: Theme.angular ? 1.4 : 0.4 }
        TextField { id: input; width: field.width; onAccepted: if (box.canAccept) box.accepted(); onCancelled: box.close() }
    }
    Column {
        width: parent.width; spacing: 14
        Choice {
            options: [{ id: "number", label: qsTr("NUMBER") }, { id: "replace", label: qsTr("REPLACE") }, { id: "add", label: qsTr("ADD") }]
            current: box.mode
            onPicked: id => { box.mode = id; box.fields[id].focusAll(); }
        }
        Row {
            visible: box.mode === "number"; width: parent.width; spacing: 12
            Field { id: base; name: qsTr("NAME  (#: WHERE THE NUMBER GOES)"); width: parent.width - 122 }
            Field { id: from; name: qsTr("START AT"); width: 110; input.validator: IntValidator { bottom: 0; top: 999999 } }
        }
        Row {
            visible: box.mode === "replace"; width: parent.width; spacing: 12
            Field { id: find; name: qsTr("FIND"); width: (parent.width - 12) / 2 }
            Field { id: by; name: qsTr("REPLACE WITH"); width: (parent.width - 12) / 2 }
        }
        Check { visible: box.mode === "replace"; text: qsTr("Match case"); checked: box.exact; onToggled: box.exact = !box.exact }
        Row {
            visible: box.mode === "add"; width: parent.width; spacing: 12
            Field { id: before; name: qsTr("AT START"); width: (parent.width - 12) / 2 }
            Field { id: after; name: qsTr("AT END"); width: (parent.width - 12) / 2 }
        }
        Rectangle {
            width: parent.width; height: Math.min(box.plan.length * 28 + 12, Math.max(68, box.height - 430)); radius: Theme.radius
            color: Theme.creamA(0.04)
            ListView {
                id: view
                anchors.fill: parent; anchors.margins: 6
                clip: true; boundsBehavior: Flickable.StopAtBounds; model: box.plan
                delegate: Item {
                    id: line
                    required property var modelData
                    width: view.width; height: 28
                    Text { x: 6; width: parent.width / 2 - 22; anchors.verticalCenter: parent.verticalCenter; text: line.modelData.e.name; elide: Text.ElideMiddle; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13 }
                    VIcon { x: parent.width / 2 - 10; anchors.verticalCenter: parent.verticalCenter; name: "forward"; size: 11; opacity: 0.4 }
                    Text { x: parent.width / 2 + 10; width: parent.width / 2 - 16; anchors.verticalCenter: parent.verticalCenter; text: line.modelData.name; elide: Text.ElideMiddle; color: line.modelData.clash ? Theme.danger : Theme.creamA(line.modelData.same ? 0.4 : 1); font.family: Theme.ui; font.pixelSize: 13; font.weight: line.modelData.same ? Font.Normal : Font.DemiBold }
                }
                ScrollBar { target: view; parent: view; anchors.right: parent.right; height: parent.height }
            }
        }
    }
}
