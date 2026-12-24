import QtQuick

// Short prompt: `ask` requests text (with `secret`, a password) and `confirm` requests a yes. Enter accepts and Esc cancels.
Dialog {
    id: box
    property string message: ""
    property bool wantsText: true
    property var answer: null
    readonly property alias field: field

    // for a file, the name without its extension is selected; with `whole`, everything
    function ask(t, value, cb, ok, secret, whole) {
        title = t; message = ""; wantsText = true; answer = cb; accept = ok || qsTr("OK");
        field.text = value;
        field.input.echoMode = secret ? TextInput.Password : TextInput.Normal;
        shown = true;
        field.input.forceActiveFocus();
        const dot = value.lastIndexOf(".");
        if (dot > 0 && !whole) field.input.select(0, dot); else field.input.selectAll();
    }
    function confirm(t, msg, cb, ok) { title = t; message = msg; wantsText = false; answer = cb; accept = ok || qsTr("OK"); popup(); }
    function yes() { if (canAccept) accepted(); }
    canAccept: !wantsText || field.text.trim() !== ""
    onAccepted: { const cb = answer, v = field.input.echoMode === TextInput.Password ? field.text : field.text.trim(); shown = false; if (cb) cb(v); }
    Column {
        width: parent.width; spacing: 12
        Text { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; text: box.message; color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 14; lineHeight: 1.15 }
        TextField { id: field; visible: box.wantsText; width: parent.width; onAccepted: box.yes(); onCancelled: box.close() }
    }
}
