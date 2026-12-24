import QtQuick
import Nakar.Parts
import ".."

// To the right of an open archive: info, extract destination, and overwrite handling.
SidePanel {
    id: panel
    property bool facts: true
    readonly property var i: app.pack.info
    readonly property int n: app.sel.count
    boxTitle: n ? "EXTRAER " + Format.plural(n, "elemento", "elementos").toUpperCase() : "EXTRAER TODO"
    boxLine: "→ " + Format.pretty(app.target, app.homeDir) + (app.wraps ? "/" + app.pack.name : "") + "/"
    boxReady: !!i
    onGo: app.actions.act("extract")
    Column {
        visible: panel.facts && !!panel.i
        width: parent.width
        Repeater {
            model: !panel.i ? [] : [["FORMATO", panel.i.format.toUpperCase()], ["DENTRO", Format.human(panel.i.size)],
                ["COMPRIMIDO", Format.human(panel.i.packed) + (panel.i.size > 0 ? "  ·  " + Math.round(100 * panel.i.packed / panel.i.size) + " %" : "")],
                ["SÓLIDO", panel.i.solid ? "SÍ" : "NO"], ["PARTES", String(panel.i.parts.length)], ["CONTRASEÑA", panel.i.encrypted ? panel.i.headersEncrypted ? "SÍ · NOMBRES CIFRADOS" : "SÍ" : "NO"]]
                .concat(panel.i.comment ? [["NOTA", panel.i.comment.trim()]] : [])
            DataRow { required property var modelData; width: parent.width; height: 28; name: modelData[0]; value: modelData[1]; alignRight: true; stacked: false; maxLines: 1 }
        }
    }
    Caption { text: "EXTRAER EN" }
    PathField { app: panel.app; path: panel.app.target; onChosen: p => panel.app.setDest(p); onAsked: panel.app.actions.act("destPick") }
    Check { width: parent.width; text: "EN UNA CARPETA NUEVA"; hint: "si trae varios"; tint: Theme.teal; checked: panel.app.prefs.get("smart"); onToggled: panel.app.actions.act("toggle:smart") }
    Check { width: parent.width; text: "ABRIRLA AL ACABAR"; tint: Theme.teal; checked: panel.app.prefs.get("openAfter"); onToggled: panel.app.actions.act("toggle:openAfter") }
    Check { width: parent.width; text: "TIRAR EL PAQUETE AL ACABAR"; tint: Theme.teal; checked: panel.app.prefs.get("trashAfter"); onToggled: panel.app.actions.act("toggle:trashAfter") }
    Caption { text: "SI YA EXISTE" }
    Chips {
        width: parent.width; perRow: 2
        options: [{ id: "ask", label: "PREGUNTAR" }, { id: "both", label: "RENOMBRAR" }, { id: "replace", label: "SOBRESCRIBIR" }, { id: "skip", label: "OMITIR" }]
        current: panel.app.prefs.get("rule"); onPicked: id => panel.app.actions.act("rule:" + id)
    }
    foot: [
        Row {
            id: acts
            width: parent.width; spacing: 6
            readonly property real each: (width - 12) / 3
            TextButton { width: acts.each; text: "PROBAR"; enabled: !!panel.i && !panel.app.work.busy; onClicked: panel.app.actions.act("test") }
            TextButton { id: add; width: acts.each; text: "AÑADIR"; enabled: panel.app.pack.canEdit && !panel.app.work.busy; onClicked: panel.app.actions.act("add") }
            TextButton { width: acts.each; text: panel.n ? "BORRAR " + panel.n : "BORRAR"; enabled: panel.app.pack.canEdit && panel.n > 0 && !panel.app.work.busy; onClicked: panel.app.actions.act("remove") }
        },
        TextLink { visible: !!panel.i && !panel.app.work.busy; text: "CONVERTIR O PONER CONTRASEÑA ›"; color: hovered ? Theme.white : Theme.teal; font.pixelSize: 12; onClicked: panel.app.actions.act("convert") },
        Text {
            visible: !!panel.i && !panel.app.pack.canEdit
            width: parent.width; wrapMode: Text.Wrap; color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 11
            text: panel.i && panel.i.parts.length > 1 ? "Un paquete dividido en partes no se modifica." : "Este formato no se modifica: conviértelo para cambiar algo."
        }
    ]
}
