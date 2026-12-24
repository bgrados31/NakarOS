import QtQuick
import Nakar.Parts

// A form field over the page: type, check, or pick. Saved into the document on blur.
Item {
    id: hole
    required property string id_
    property var field: ({ box: [0, 0, 0, 0] })
    readonly property var now: sheet.doc.fields.find(f => f.id === id_) || null
    onNowChanged: if (now) field = now
    Component.onCompleted: if (now) field = now
    required property Item sheet
    readonly property var doc: sheet.doc
    readonly property bool locked: !!field.readOnly || !doc.canEdit
    readonly property bool typed: field.type === "text"
    x: field.box[0] * sheet.width; y: field.box[1] * sheet.height; width: field.box[2] * sheet.width; height: field.box[3] * sheet.height
    function set(v) { doc.change([{ op: "field", id: field.id, value: v }]); }
    Rectangle { anchors.fill: parent; color: Theme.fade(Theme.red, mouse.containsMouse || input.activeFocus ? 0.16 : 0.07); border.width: input.activeFocus ? 1.5 : 0.5; border.color: Theme.fade(Theme.red, input.activeFocus ? 1 : 0.4); visible: !hole.locked; radius: hole.typed ? 0 : 2 }
    Rectangle { anchors.fill: parent; visible: input.visible; color: hole.sheet.app.night ? "#1b1b1f" : "#ffffff" }
    MouseArea {
        id: mouse
        anchors.fill: parent; enabled: !hole.locked; hoverEnabled: true
        cursorShape: hole.typed ? Qt.IBeamCursor : Qt.PointingHandCursor
        onClicked: {
            const f = hole.field;
            if (f.type === "text") hole.edit();
            else if (f.type === "check") hole.set(!f.value);
            else if (f.type === "radio") hole.set(true);
            else if (f.type === "combo" || f.type === "list") {
                const p = hole.mapToItem(null, 0, hole.height + 2);
                hole.sheet.app.pickOption(p, f.options || [], f.value, v => hole.set(v));
            } else if (f.type === "sign") { hole.sheet.app.tool.name = "sign"; hole.sheet.app.draw.put({ page: f.page, x: f.box[0] + f.box[2] / 2, y: f.box[1] + f.box[3] / 2 }); }
        }
        Tip { shown: mouse.containsMouse && text !== "" && !input.activeFocus; text: hole.field.label || "" }
    }
    function edit() { input.text = field.value || ""; input.visible = true; input.forceActiveFocus(); input.selectAll(); }
    TextEdit {
        id: input
        visible: false
        anchors.fill: parent; anchors.margins: 2; clip: true
        verticalAlignment: hole.field.multiline ? TextEdit.AlignTop : TextEdit.AlignVCenter
        wrapMode: hole.field.multiline ? TextEdit.Wrap : TextEdit.NoWrap; textFormat: TextEdit.PlainText; selectByMouse: true
        color: hole.sheet.app.night ? "#f2f2f2" : "#111111"; selectionColor: Theme.red; selectedTextColor: Theme.redText
        font.family: "Noto Sans"; font.pixelSize: Math.max(7, Math.min(hole.field.multiline ? 12 * hole.sheet.paper.scale_ : hole.height * 0.68, 12 * hole.sheet.paper.scale_)) // untranslated
        function done() { if (!visible) return; visible = false; if (text !== (hole.field.value || "")) hole.set(hole.field.max ? text.slice(0, hole.field.max) : text); }
        onActiveFocusChanged: if (!activeFocus) done()
        Keys.onPressed: ev => {
            const enter = ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter;
            if (ev.key === Qt.Key_Tab || ev.key === Qt.Key_Backtab) { const d = ev.key === Qt.Key_Tab ? 1 : -1; hole.sheet.app.nextField(hole.field, d); ev.accepted = true; }
            else if (ev.key === Qt.Key_Escape || (enter && !hole.field.multiline)) { hole.sheet.app.refocus(); ev.accepted = true; }
        }
    }
    Connections { target: hole.sheet.app; function onFieldAsked(id) { if (id === hole.field.id) { if (hole.typed) hole.edit(); } } }
}
