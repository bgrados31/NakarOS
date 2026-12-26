import QtQuick
import Nakar.Parts

// A folder: type it or pick it.
Row {
    id: row
    required property var app
    property string path: ""
    signal chosen(string path)
    signal asked()
    width: parent.width; spacing: 6
    function show() { field.text = Format.pretty(path, app.homeDir); field.input.cursorPosition = 0; }
    onPathChanged: show()
    Component.onCompleted: show()
    PackField {
        id: field
        width: parent.width - change.width - 6
        input.onEditingFinished: { const t = text.trim(), p = (t === "~" || t.startsWith("~/") ? row.app.homeDir + t.slice(1) : t).replace(/(.)\/+$/, "$1"); if (p.startsWith("/") && p !== row.path) row.chosen(p); row.show(); }
        onAccepted: row.app.refocus(); onCancelled: { row.show(); row.app.refocus(); }
    }
    ActionButton { id: change; height: field.height; text: qsTr("CHANGE"); onClicked: row.asked() }
}
