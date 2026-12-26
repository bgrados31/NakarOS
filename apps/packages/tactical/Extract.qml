import QtQuick
import Nakar.Parts
import ".."

// To the right of an open archive: info, extract destination, and overwrite handling.
SidePanel {
    id: panel
    property bool facts: true
    readonly property var i: app.pack.info
    readonly property int n: app.sel.count
    boxTitle: n ? Format.plural(n, qsTr("Extract %1 item"), qsTr("Extract %1 items")).toUpperCase() : qsTr("Extract all")
    boxLine: "→ " + Format.pretty(app.target, app.homeDir) + (app.wraps ? "/" + app.pack.name : "") + "/"
    boxReady: !!i
    onGo: app.actions.act("extract")
    Column {
        visible: panel.facts && !!panel.i
        width: parent.width
        Repeater {
            model: !panel.i ? [] : [[qsTr("Format"), panel.i.format.toUpperCase()], [qsTr("INSIDE"), Format.human(panel.i.size)],
                [qsTr("Compressed"), Format.human(panel.i.packed) + (panel.i.size > 0 ? "  ·  " + qsTr("%1%").arg(Math.round(100 * panel.i.packed / panel.i.size)) : "")],
                [qsTr("Solid"), panel.i.solid ? qsTr("Yes").toUpperCase() : qsTr("No").toUpperCase()], [qsTr("PARTS"), String(panel.i.parts.length)], [qsTr("Password"), panel.i.encrypted ? panel.i.headersEncrypted ? qsTr("Yes, including names").toUpperCase() : qsTr("Yes").toUpperCase() : qsTr("No").toUpperCase()]]
                .concat(panel.i.comment ? [[qsTr("Note"), panel.i.comment.trim()]] : [])
            DataRow { required property var modelData; width: parent.width; height: 28; name: modelData[0]; value: modelData[1]; alignRight: true; stacked: false; maxLines: 1 }
        }
    }
    Caption { text: qsTr("Extract to") }
    PathField { app: panel.app; path: panel.app.target; onChosen: p => panel.app.setDest(p); onAsked: panel.app.actions.act("destPick") }
    Toggle { width: parent.width; text: qsTr("In a new folder").toUpperCase(); hint: qsTr("if multiple items"); checked: panel.app.prefs.get("smart"); onToggled: panel.app.actions.act("toggle:smart") }
    Toggle { width: parent.width; text: qsTr("Open folder when done").toUpperCase(); checked: panel.app.prefs.get("openAfter"); onToggled: panel.app.actions.act("toggle:openAfter") }
    Toggle { width: parent.width; text: qsTr("Move archive to Trash when done").toUpperCase(); checked: panel.app.prefs.get("trashAfter"); onToggled: panel.app.actions.act("toggle:trashAfter") }
    Caption { text: qsTr("If it already exists") }
    Chips {
        width: parent.width; perRow: 2
        options: [{ id: "ask", label: qsTr("Ask", "if file exists").toUpperCase() }, { id: "both", label: qsTr("Rename").toUpperCase() }, { id: "replace", label: qsTr("Replace").toUpperCase() }, { id: "skip", label: qsTr("SKIP") }]
        current: panel.app.prefs.get("rule"); onPicked: id => panel.app.actions.act("rule:" + id)
    }
    foot: [
        Row {
            id: acts
            width: parent.width; spacing: 6
            readonly property real each: (width - 12) / 3
            ActionButton { width: acts.each; text: qsTr("Test").toUpperCase(); enabled: !!panel.i && !panel.app.work.busy; onClicked: panel.app.actions.act("test") }
            ActionButton { id: add; width: acts.each; text: qsTr("Add").toUpperCase(); enabled: panel.app.pack.canEdit && !panel.app.work.busy; onClicked: panel.app.actions.act("add") }
            ActionButton { width: acts.each; text: panel.n ? qsTr("Delete %1").arg(panel.n).toUpperCase() : qsTr("Delete").toUpperCase(); danger: true; enabled: panel.app.pack.canEdit && panel.n > 0 && !panel.app.work.busy; onClicked: panel.app.actions.act("remove") }
        },
        TextLink { visible: !!panel.i && !panel.app.work.busy; text: qsTr("Convert or set a password ›").toUpperCase(); color: hovered ? Theme.white : Theme.teal; font.pixelSize: 12; onClicked: panel.app.actions.act("convert") },
        Text {
            visible: !!panel.i && !panel.app.pack.canEdit
            width: parent.width; wrapMode: Text.Wrap; color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 11
            text: panel.i && panel.i.parts.length > 1 ? qsTr("Split archives can't be edited") : qsTr("This format can't be edited: convert it to change something.")
        }
    ]
}
