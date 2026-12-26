import QtQuick
import Nakar.Parts
import ".."

// To the right of items to compress: name, format, and options. Features unsupported by a format are disabled.
SidePanel {
    id: panel
    readonly property var m: app.make
    readonly property bool odd: m.split > 0 && [100, 700, 4000].indexOf(m.split) < 0
    property bool own: false                     // volume size set by the user
    boxTitle: app.converting ? qsTr("CONVERT") : m.several ? qsTr("Create %1 archives").arg(m.items.length) : qsTr("Create archive")
    boxLine: "→ " + (m.canSplit && m.split ? qsTr("%1  ·  parts of %2").arg(Format.pretty(m.several ? m.folder + "/«" + qsTr("name") + "»." + m.format : m.file, app.homeDir)).arg(m.split >= 1000 ? m.split / 1000 + " GB" : m.split + " MB") : Format.pretty(m.several ? m.folder + "/«" + qsTr("name") + "»." + m.format : m.file, app.homeDir))
    boxReady: m.ready
    onGo: app.actions.act("create")
    TextLink { visible: panel.app.converting; text: qsTr("‹  Back to the archive").toUpperCase(); color: hovered ? Theme.white : Theme.teal; font.pixelSize: 12; enabled: !panel.app.work.busy; onClicked: { panel.app.converting = false; panel.app.refocus(); } }
    Caption { text: panel.app.converting ? qsTr("Name of the new one") : qsTr("Name") }
    PackField {
        id: name
        width: parent.width; suffix: "." + panel.m.format; text: panel.m.name; enabled: !panel.m.several; opacity: enabled ? 1 : 0.4
        input.onTextEdited: panel.m.name = text
        Connections { target: panel.m; function onNameChanged() { if (name.text !== panel.m.name) name.text = panel.m.name; } }
        onAccepted: panel.go(); onCancelled: panel.app.refocus()
    }
    Caption { text: qsTr("Format") }
    Chips { width: parent.width; perRow: 4; options: panel.m.formats; current: panel.m.format; onPicked: id => panel.m.format = id }
    Caption { text: qsTr("Compression") }
    Chips {
        width: parent.width; perRow: 3
        options: panel.m.levels.map((l, i) => ({ id: i + 1, label: l.toUpperCase(), can: panel.m.canLevel }))
        current: panel.m.canLevel ? panel.m.level : 0; onPicked: id => panel.m.level = id
    }
    Caption { text: panel.m.canPassword ? qsTr("Password (optional)") : qsTr("Password  ·  ZIP and 7Z only") }
    PackField {
        id: pw
        property bool seen: false
        width: parent.width; hint: qsTr("No password"); text: panel.m.password; enabled: panel.m.canPassword; opacity: enabled ? 1 : 0.4
        input.echoMode: seen ? TextInput.Normal : TextInput.Password; input.rightPadding: 34
        input.onTextEdited: panel.m.password = text
        Connections { target: panel.m; function onPasswordChanged() { if (pw.text !== panel.m.password) pw.text = panel.m.password; } }
        onAccepted: panel.go(); onCancelled: panel.app.refocus()
        VIcon { visible: pw.text !== ""; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; name: "eye"; size: 16; color: pw.seen ? Theme.teal : Theme.creamA(0.6); MouseArea { anchors.fill: parent; anchors.margins: -8; cursorShape: Qt.PointingHandCursor; onClicked: pw.seen = !pw.seen } }
    }
    component Option: Toggle { width: parent.width }
    Option { text: qsTr("Encrypt file names too").toUpperCase(); hint: "7z"; enabled: panel.m.format === "7z" && panel.m.password !== ""; checked: panel.m.encryptNames; onToggled: panel.m.encryptNames = !panel.m.encryptNames }
    Caption { text: qsTr("Split into volumes") }
    Chips {
        width: parent.width
        options: [{ id: 0, label: qsTr("No").toUpperCase() }, { id: 100, label: "100 MB", can: panel.m.canSplit }, { id: 700, label: "700 MB", can: panel.m.canSplit }, { id: 4000, label: "4 GB", can: panel.m.canSplit }, { id: -1, label: qsTr("Other", "one").toUpperCase(), can: panel.m.canSplit }]
        current: !panel.m.canSplit ? 0 : panel.own || panel.odd ? -1 : panel.m.split
        onPicked: id => { panel.own = id < 0; if (id >= 0) panel.m.split = id; else size.focusAll(); }
    }
    PackField {
        id: size
        visible: panel.m.canSplit && (panel.own || panel.odd)
        width: parent.width; suffix: "MB"; hint: qsTr("Size of each part"); text: panel.m.split ? String(panel.m.split) : ""
        input.validator: IntValidator { bottom: 1; top: 999999 }
        input.onTextEdited: panel.m.split = +text || 0
        onAccepted: panel.app.refocus(); onCancelled: panel.app.refocus()
    }
    Item { width: 1; height: 2 }
    Option { text: qsTr("Solid compression").toUpperCase(); hint: qsTr("smaller, 7z"); enabled: panel.m.format === "7z"; checked: panel.m.solid; onToggled: panel.m.solid = !panel.m.solid }
    Option { visible: !panel.app.converting; text: qsTr("Skip junk files").toUpperCase(); hint: qsTr("like Thumbs.db"); checked: panel.m.junk; onToggled: panel.m.junk = !panel.m.junk }
    Option { text: qsTr("Verify when done").toUpperCase(); checked: panel.m.verify; onToggled: panel.m.verify = !panel.m.verify }
    Option { visible: !panel.app.converting; text: qsTr("One archive per item").toUpperCase(); enabled: panel.m.items.length > 1; checked: panel.m.separate; onToggled: panel.m.separate = !panel.m.separate }
    Option { text: panel.app.converting ? qsTr("Move original to Trash").toUpperCase() : qsTr("Move originals to Trash").toUpperCase(); checked: panel.m.trashAfter; onToggled: panel.m.trashAfter = !panel.m.trashAfter }
    Item { width: 1; height: 2 }
    Caption { text: qsTr("Saved in") }
    PathField { app: panel.app; path: panel.m.folder; onChosen: p => panel.m.folder = p; onAsked: panel.app.actions.act("makeFolder") }
    Item { width: 1; height: 2 }
}
