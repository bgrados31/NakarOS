import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."

// A document styled like a match history row: cover, type, when it was opened, and progress.
Item {
    id: row
    required property var app
    required property var entry
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property color tint: Kinds.tint("doc", entry.suffix)
    readonly property var at: { const p = (app.prefs.get("places") || {})[entry.path]; return p && p.of > 1 ? p : null; }
    readonly property string kind: ({ pdf: "DOCUMENTO PDF", sheet: "HOJA DE CÁLCULO", slides: "PRESENTACIÓN" })[entry.group] || (["txt", "md", "log"].indexOf(entry.suffix) >= 0 ? "TEXTO" : "DOCUMENTO DE TEXTO")
    readonly property var when: { const f = Format.when(entry.when).split(" · "); return [f[0].trim(), (f[1] || "").trim()]; }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Theme.mix(Theme.nav, row.tint, pick.hovered ? 0.42 : 0.32) }
            GradientStop { position: 1; color: Theme.mix(Theme.nav, row.tint, pick.hovered ? 0.3 : 0.18) }
        }
    }
    Rectangle { width: 4; height: parent.height; color: row.picked ? Theme.cream : row.tint }
    Rectangle { visible: row.picked; anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.cream }
    Item {
        id: face
        x: 14; y: 6; width: 44; height: parent.height - 12
        Image {
            id: pic
            readonly property real k: implicitWidth ? Math.min(face.width / implicitWidth, face.height / implicitHeight) : 0
            anchors.centerIn: parent; width: implicitWidth * k; height: implicitHeight * k; source: row.app.listing.picture(row.entry); asynchronous: true; sourceSize.width: 160; mipmap: true; smooth: true
        }
        Sheet { visible: pic.status !== Image.Ready; anchors.centerIn: parent; height: parent.height; width: height / 1.3; entry: row.entry }
    }
    Column {
        x: 74; width: Math.max(60, parent.width - x - (row.width >= 520 ? 262 : row.width >= 360 ? 110 : 54)); anchors.verticalCenter: parent.verticalCenter; spacing: 1
        Text { visible: row.width >= 300; width: parent.width; elide: Text.ElideRight; text: row.kind; color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
        Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: Format.stem(row.entry.name) || row.entry.name; color: Theme.white; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold }
        Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: Format.human(row.entry.size) + "   " + row.entry.meta; color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 11 }
    }
    Column {
        visible: row.width >= 360
        anchors.right: parent.right; anchors.rightMargin: row.width >= 520 ? 182 : 50; anchors.verticalCenter: parent.verticalCenter
        Title { anchors.right: parent.right; text: row.when[0].toUpperCase(); size: 21; color: Theme.mix(row.tint, Theme.white, 0.35) }
        Text { anchors.right: parent.right; text: row.when[1]; color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold }
    }
    Text {
        visible: row.width >= 520
        anchors.right: parent.right; anchors.rightMargin: 54; anchors.verticalCenter: parent.verticalCenter; width: 116; horizontalAlignment: Text.AlignRight; elide: Text.ElideRight
        text: row.at ? row.at.end ? "LEÍDO" : "PÁGINA " + (row.at.page + 1) + " / " + row.at.of : row.entry.used ? "ABIERTO" : "SIN ABRIR"
        color: row.at && !row.at.end ? Theme.gold : Theme.creamA(0.55); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
    }
    VIcon { visible: row.app.isStarred(row.entry.path); x: 6; y: 3; name: "star"; size: 13; color: Theme.gold }
    Rectangle { visible: !!row.at; anchors.bottom: parent.bottom; x: 4; height: 2; width: row.at ? (parent.width - 4) * (row.at.end ? 1 : row.at.page / Math.max(1, row.at.of - 1)) : 0; color: row.tint }
    Pick { id: pick; app: row.app; entry: row.entry; face: row }
    Rectangle {
        anchors.right: parent.right; anchors.rightMargin: 8; y: 8; width: 30; height: parent.height - 16; color: go.containsMouse ? Theme.creamA(0.2) : "transparent"; border.width: 1; border.color: Theme.creamA(0.3)
        VIcon { anchors.centerIn: parent; name: "folder"; size: 14; color: Theme.cream }
        MouseArea { id: go; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.app.revealPath(row.entry.path) }
        Tip { shown: go.containsMouse; text: "Mostrar en Colección" }
    }
}
