import QtQuick
import Quickshell.Io
import Nakar.Parts

// A document without a preview image, as a sheet: text or tables show the beginning; others show their type icon.
Rectangle {
    id: sheet
    required property var entry
    readonly property bool readable: ["txt", "md", "markdown", "csv", "tsv", "log"].indexOf(entry.suffix) >= 0 && entry.size > 0 && entry.size < 1500000 && visible
    readonly property bool columns: entry.suffix === "csv" || entry.suffix === "tsv"
    readonly property color tint: Kinds.tint("doc", entry.suffix)
    property string words: ""
    radius: Theme.angular ? 0 : 5; color: Theme.dark ? Theme.mix(Theme.panel, "#ffffff", 0.06) : "#ffffff"; border.width: 1; border.color: Theme.creamA(0.12)
    FileView {
        path: sheet.readable ? sheet.entry.path : ""
        onPathChanged: sheet.words = ""
        printErrors: false
        onLoaded: sheet.words = text().slice(0, 900).replace(/\t/g, "   ").split("\n").slice(0, 26).map(l => sheet.columns ? l.replace(/[;,]/g, "   ") : l).join("\n")
    }
    Item {
        anchors.fill: parent; anchors.margins: sheet.width * 0.1; clip: true
        Text { visible: text !== ""; width: parent.width; text: sheet.words; textFormat: Text.PlainText; wrapMode: sheet.columns ? Text.NoWrap : Text.Wrap; color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: Math.max(5, Math.round(sheet.width / 19)); lineHeight: 1.15 }
    }
    VIcon { visible: sheet.words === ""; anchors.centerIn: parent; name: ({ sheet: "sheet", slides: "slides" })[sheet.entry.group] || "docs"; size: sheet.width * 0.36; color: Theme.angular ? Theme.creamA(0.7) : Theme.mix(sheet.tint, Theme.cream, 0.25) }
}
