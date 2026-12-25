import QtQuick
import Nakar.Parts
import ".."

// To the right of items to compress: name, format, and options. Features unsupported by a format are disabled.
SidePanel {
    id: panel
    readonly property var m: app.make
    readonly property bool odd: m.split > 0 && [100, 700, 4000].indexOf(m.split) < 0
    property bool own: false                     // volume size set by the user
    boxTitle: app.converting ? "CONVERTIR" : m.several ? "CREAR " + m.items.length + " PAQUETES" : "CREAR PAQUETE"
    boxLine: "→ " + Format.pretty(m.several ? m.folder + "/«nombre»." + m.format : m.file, app.homeDir) + (m.canSplit && m.split ? "  ·  partes de " + (m.split >= 1000 ? m.split / 1000 + " GB" : m.split + " MB") : "")
    boxReady: m.ready
    onGo: app.actions.act("create")
    TextLink { visible: panel.app.converting; text: "‹  VOLVER AL PAQUETE"; color: hovered ? Theme.white : Theme.teal; font.pixelSize: 12; enabled: !panel.app.work.busy; onClicked: { panel.app.converting = false; panel.app.refocus(); } }
    Caption { text: panel.app.converting ? "NOMBRE DEL NUEVO" : "NOMBRE" }
    PackField {
        id: name
        width: parent.width; suffix: "." + panel.m.format; text: panel.m.name; enabled: !panel.m.several; opacity: enabled ? 1 : 0.4
        input.onTextEdited: panel.m.name = text
        Connections { target: panel.m; function onNameChanged() { if (name.text !== panel.m.name) name.text = panel.m.name; } }
        onAccepted: panel.go(); onCancelled: panel.app.refocus()
    }
    Caption { text: "FORMATO" }
    Chips { width: parent.width; perRow: 4; options: panel.m.formats; current: panel.m.format; onPicked: id => panel.m.format = id }
    Caption { text: "COMPRESIÓN" }
    Chips {
        width: parent.width; perRow: 3
        options: ["MÍNIMA", "RÁPIDA", "NORMAL", "ALTA", "MÁXIMA"].map((l, i) => ({ id: i + 1, label: l, can: panel.m.canLevel }))
        current: panel.m.canLevel ? panel.m.level : 0; onPicked: id => panel.m.level = id
    }
    Caption { text: panel.m.canPassword ? "CONTRASEÑA (OPCIONAL)" : "CONTRASEÑA  ·  SOLO ZIP Y 7Z" }
    PackField {
        id: pw
        property bool seen: false
        width: parent.width; hint: "sin contraseña"; text: panel.m.password; enabled: panel.m.canPassword; opacity: enabled ? 1 : 0.4
        input.echoMode: seen ? TextInput.Normal : TextInput.Password; input.rightPadding: 34
        input.onTextEdited: panel.m.password = text
        Connections { target: panel.m; function onPasswordChanged() { if (pw.text !== panel.m.password) pw.text = panel.m.password; } }
        onAccepted: panel.go(); onCancelled: panel.app.refocus()
        VIcon { visible: pw.text !== ""; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; name: "eye"; size: 16; color: pw.seen ? Theme.teal : Theme.creamA(0.6); MouseArea { anchors.fill: parent; anchors.margins: -8; cursorShape: Qt.PointingHandCursor; onClicked: pw.seen = !pw.seen } }
    }
    component Option: Toggle { width: parent.width }
    Option { text: "CIFRAR TAMBIÉN LOS NOMBRES"; hint: "7z"; enabled: panel.m.format === "7z" && panel.m.password !== ""; checked: panel.m.encryptNames; onToggled: panel.m.encryptNames = !panel.m.encryptNames }
    Caption { text: "DIVIDIR EN PARTES" }
    Chips {
        width: parent.width
        options: [{ id: 0, label: "NO" }, { id: 100, label: "100 MB", can: panel.m.canSplit }, { id: 700, label: "700 MB", can: panel.m.canSplit }, { id: 4000, label: "4 GB", can: panel.m.canSplit }, { id: -1, label: "OTRO", can: panel.m.canSplit }]
        current: !panel.m.canSplit ? 0 : panel.own || panel.odd ? -1 : panel.m.split
        onPicked: id => { panel.own = id < 0; if (id >= 0) panel.m.split = id; else size.focusAll(); }
    }
    PackField {
        id: size
        visible: panel.m.canSplit && (panel.own || panel.odd)
        width: parent.width; suffix: "MB"; hint: "tamaño de cada parte"; text: panel.m.split ? String(panel.m.split) : ""
        input.validator: IntValidator { bottom: 1; top: 999999 }
        input.onTextEdited: panel.m.split = +text || 0
        onAccepted: panel.app.refocus(); onCancelled: panel.app.refocus()
    }
    Item { width: 1; height: 2 }
    Option { text: "COMPRESIÓN SÓLIDA"; hint: "más pequeño, 7z"; enabled: panel.m.format === "7z"; checked: panel.m.solid; onToggled: panel.m.solid = !panel.m.solid }
    Option { visible: !panel.app.converting; text: "SIN ARCHIVOS DE SOBRA"; hint: "como Thumbs.db"; checked: panel.m.junk; onToggled: panel.m.junk = !panel.m.junk }
    Option { text: "PROBAR AL TERMINAR"; checked: panel.m.verify; onToggled: panel.m.verify = !panel.m.verify }
    Option { visible: !panel.app.converting; text: "UN PAQUETE POR CADA ELEMENTO"; enabled: panel.m.items.length > 1; checked: panel.m.separate; onToggled: panel.m.separate = !panel.m.separate }
    Option { text: panel.app.converting ? "ENVIAR EL ORIGINAL A LA PAPELERA" : "ENVIAR LOS ORIGINALES A LA PAPELERA"; checked: panel.m.trashAfter; onToggled: panel.m.trashAfter = !panel.m.trashAfter }
    Item { width: 1; height: 2 }
    Caption { text: "SE GUARDA EN" }
    PathField { app: panel.app; path: panel.m.folder; onChosen: p => panel.m.folder = p; onAsked: panel.app.actions.act("makeFolder") }
    Item { width: 1; height: 2 }
}
