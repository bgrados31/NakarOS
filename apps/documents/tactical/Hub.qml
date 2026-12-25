import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import "Families.js" as Families

// Summary, like the competitive panel: the card of the theme, or the family of the document, how much of it has been read and the main
// action; below, a golden box with what there is in it, and the other actions as diamonds.
Item {
    id: hub
    required property var app
    property string sortName: ""
    property int page: 0
    readonly property var doc: app.doc
    readonly property var i: doc.info || ({})
    readonly property bool home: app.mode === "home"
    readonly property var all: app.listing.all
    readonly property var reading: home ? app.listing.reading.slice(0, 3) : []
    readonly property color tint: home ? Theme.crest.color || Families.of("pdf").card : Families.of(doc.sort).card
    readonly property bool paged: app.paged && doc.pages > 1
    readonly property int opened: { const t = new Date().setHours(0, 0, 0, 0); return all.filter(e => e.used >= t).length; }
    readonly property real share: home ? opened / Math.max(1, all.length) : paged ? (page + 1) / doc.pages : 0
    readonly property string ext: (Format.ext(doc.file) || "txt").toUpperCase()
    readonly property var facts: home ? [] : [i.title ? [qsTr("Title"), i.title] : null, i.author ? [qsTr("Author"), i.author] : null, app.paged ? [qsTr("Pages"), doc.pages] : app.sheeted ? [qsTr("Sheets"), (i.sheets || []).length] : null,
        i.sizes && i.sizes[0] ? [qsTr("Page size"), Math.round(i.sizes[0][0] / 72 * 25.4) + " × " + Math.round(i.sizes[0][1] / 72 * 25.4) + " mm"] : null, i.size ? [qsTr("Weight", "file"), Format.human(i.size)] : null, i.modified ? [qsTr("Modified"), Format.when(i.modified)] : null, doc.notes.length ? [qsTr("Notes"), doc.notes.length] : null].filter(x => x)
    readonly property string contents: {
        const c = {}; all.forEach(e => c[e.group] = (c[e.group] || 0) + 1);
        const p = [["pdf", "PDF", "PDF"], ["text", qsTr("text document"), qsTr("text documents")], ["sheet", qsTr("spreadsheet"), qsTr("spreadsheets")], ["slides", qsTr("presentation"), qsTr("presentations")]].filter(x => c[x[0]]).map(x => Format.plural(c[x[0]], x[1], x[2]));
        return !p.length ? qsTr("There are no documents in Downloads, Documents or Desktop")
            : qsTr("%1 in Downloads, Documents and Desktop").arg(p.length > 1 ? qsTr("%1 and %2").arg(p.slice(0, -1).join(", ")).arg(p[p.length - 1]) : p[0]);
    }
    readonly property real cw: Math.round(width * 0.86)
    readonly property real cx: Math.round((width - cw) / 2)

    Rectangle {
        id: card
        x: hub.cx; width: hub.cw; height: Math.min(Math.max(hub.height * 0.65, 220), 395)
        border.width: 1; border.color: Qt.rgba(0.78, 0.9, 1, 0.22)
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.fade(hub.tint, 0.97) }
            GradientStop { position: 0.5; color: Theme.fade(Qt.darker(hub.tint, 2.1), 0.9) }
            GradientStop { position: 1; color: Theme.fade("#1b2236", 0.22) }
        }
        Rectangle {      // the light that falls on the emblem
            anchors.horizontalCenter: parent.horizontalCenter; width: parent.width * 0.62; height: parent.height * 0.55
            gradient: Gradient { GradientStop { position: 0; color: Qt.rgba(1, 1, 1, 0.09) } GradientStop { position: 1; color: "transparent" } }
        }
        Shape {
            anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
            ShapePath { strokeWidth: 1.3; strokeColor: Qt.rgba(0.92, 0.94, 1, 0.5); fillColor: "transparent"; joinStyle: ShapePath.RoundJoin; capStyle: ShapePath.RoundCap
                PathSvg { readonly property real w: card.width; readonly property real a: card.height * 0.17; readonly property real b: card.height * 0.8; path: "M5 " + (a - 9) + " L14 " + a + " V" + b + " L5 " + (b + 9) + " M" + (w - 5) + " " + (a - 9) + " L" + (w - 14) + " " + a + " V" + b + " L" + (w - 5) + " " + (b + 9) } }
        }
        Column {
            id: mid
            readonly property real k: Math.min(1, (card.height - 70) / Math.max(1, height))
            visible: k >= 0.45; scale: k; transformOrigin: Item.Top
            anchors.horizontalCenter: parent.horizontalCenter; y: 18; width: parent.width - 60; spacing: 12
            Item {
                anchors.horizontalCenter: parent.horizontalCenter; width: 140; height: 140
                // at the pixels it takes: brought down by the graphics card it goes soft
                Image { id: badge; visible: hub.home && status === Image.Ready; anchors.fill: parent; source: hub.home ? Theme.crest.picture || "" : ""; readonly property int px: Math.round(140 * mid.k * Screen.devicePixelRatio); sourceSize: Qt.size(px, px); fillMode: Image.PreserveAspectFit }
                Rectangle { id: disc; visible: !badge.visible; anchors.fill: parent; anchors.margins: 4; radius: width / 2; color: "#d6d6dc" }
                Rectangle { visible: disc.visible; anchors.fill: parent; anchors.margins: 12; radius: width / 2; color: "transparent"; border.width: 1; border.color: Qt.rgba(0, 0, 0, 0.14) }
                VIcon { visible: disc.visible && hub.home; anchors.centerIn: parent; name: "mark"; size: 60; color: Theme.nav }
                Title { visible: !hub.home; anchors.centerIn: parent; anchors.verticalCenterOffset: 3; text: hub.ext; size: text.length > 3 ? 40 : 50; color: Theme.nav }
            }
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; lineHeight: 0.85; text: (hub.home ? qsTr("Documents") : hub.sortName).toUpperCase(); size: 40; color: Theme.white }
            Text { visible: hub.home && hub.all.length > 0; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: hub.all.length; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold }
            Item {
                visible: hub.home ? hub.all.length > 0 : hub.paged
                width: parent.width; height: 26
                Text { anchors.horizontalCenter: parent.horizontalCenter; y: -6; text: (hub.home ? qsTr("Opened today: %1 of %2").arg(hub.opened).arg(hub.all.length) : qsTr("Page %1 of %2").arg(hub.page + 1).arg(hub.doc.pages)).toUpperCase(); color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1 }
                Rectangle { y: 11; width: 6; height: 4; color: Theme.cream }
                Rectangle { x: parent.width - 6; y: 11; width: 6; height: 4; color: Theme.cream }
                Rectangle { x: 12; y: 12; width: parent.width - 24; height: 2; color: Theme.creamA(0.25); Rectangle { width: parent.width * hub.share; height: 2; color: Theme.white; Behavior on width { NumberAnimation { duration: 160 } } } }
            }
        }
        Rectangle {
            readonly property color base: Theme.mix("#c92f4a", Theme.red, hub.app.dirty ? 1 : 0)
            anchors.bottom: parent.bottom; anchors.bottomMargin: 4; x: 4; width: parent.width - 8; height: 38; color: main.containsMouse ? Qt.lighter(base, 1.18) : base
            Text { anchors.centerIn: parent; text: (hub.home ? qsTr("Open Files") : hub.app.dirty ? qsTr("Save") : hub.app.doc.sort === "slides" ? qsTr("Present") : qsTr("Show in Files")).toUpperCase(); color: Theme.white; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Bold; font.letterSpacing: 0.6 }
            MouseArea { id: main; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: hub.home ? hub.app.openFolder(hub.app.listing.folder || hub.app.places.xdg.DOCUMENTS) : hub.app.actions.act(hub.app.dirty ? "save" : hub.app.doc.sort === "slides" ? "show" : "reveal") }
        }
    }

    Text { id: cap; visible: box.visible; x: hub.cx + 2; y: card.height + 12; text: (hub.reading.length ? qsTr("Keep reading") : hub.home ? qsTr("What is in them") : qsTr("Details")).toUpperCase(); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.2 }
    Item {
        id: box
        visible: height > 60
        x: hub.cx; y: cap.y + 18; width: hub.cw; height: Math.max(0, fits)
        // never a row cut in half: what does not fit is reached with the wheel
        readonly property real room: hub.height - y - (links.visible ? 50 : 0)
        readonly property real fits: list.height + 26 <= room || !hub.facts.length ? Math.min(list.height + 26, room) : 73 + Math.floor((room - 73) / 21) * 21
        Rectangle {
            anchors.fill: parent; clip: true
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Theme.mix("#0c0a07", Theme.gold, 0.01) }
                GradientStop { position: 0.42; color: Theme.mix("#0c0a07", Theme.gold, 0.06) }
                GradientStop { position: 0.68; color: Theme.mix("#0c0a07", Theme.gold, 0.27) }
                GradientStop { position: 1; color: Theme.mix("#0c0a07", Theme.gold, 0.47) }
            }
            Item {      // the arrow and the plate behind the emblem
                x: parent.width * 0.56; width: parent.width * 0.44; height: parent.height; clip: true
                Rectangle { x: 6; y: -parent.height * 0.12; width: 4; height: parent.height * 0.62; rotation: -32; transformOrigin: Item.Bottom; color: Theme.fade(Theme.gold, 0.3); antialiasing: true }
                Rectangle { x: 6; y: parent.height * 0.5; width: 4; height: parent.height * 0.62; rotation: 32; transformOrigin: Item.Top; color: Theme.fade(Theme.gold, 0.3); antialiasing: true }
                Rectangle { x: parent.width * 0.42; y: parent.height * 0.12; width: parent.height * 0.62; height: width; rotation: 45; color: Theme.fade(Theme.gold, 0.13); antialiasing: true }
            }
            VIcon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: Math.min(96, parent.height * 0.62); color: Theme.gold; opacity: 0.32 }
        }
        Flickable {
            id: flick
            anchors.fill: parent; contentHeight: list.height + 26; clip: true; boundsBehavior: Flickable.StopAtBounds
            Column {
                id: list
                x: 16; y: 13; width: flick.width - 36; spacing: 8
                Column {
                    width: parent.width
                    Title { width: parent.width; text: (hub.home ? qsTr("Your documents") : Format.stem(hub.doc.name || "")).toUpperCase(); size: 27; font.letterSpacing: 0.5 }
                    Text { text: "#" + (hub.home ? Format.plural(hub.all.length, qsTr("file"), qsTr("files")).toUpperCase() : hub.ext); color: Theme.mix(Theme.teal, Theme.white, 0.3); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.2 }
                }
                Text { visible: hub.home && !hub.reading.length; width: parent.width; wrapMode: Text.WordWrap; text: hub.contents; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium; lineHeight: 1.2 }
                Column {
                    visible: hub.facts.length > 0
                    width: parent.width; spacing: 3
                    Repeater {
                        model: hub.facts
                        Item {
                            required property var modelData
                            width: list.width; height: 18
                            Text { width: 112; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; text: modelData[0].toUpperCase(); color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
                            Text { x: 118; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: modelData[1]; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
                        }
                    }
                }
                Repeater {
                    model: hub.reading
                    Item {
                        id: go
                        required property var modelData
                        width: list.width; height: 34
                        Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: Format.stem(go.modelData.name); color: over.containsMouse ? Theme.teal : Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
                        Text { y: 17; text: qsTr("Page %1 of %2").arg(go.modelData.page + 1).arg(go.modelData.of).toUpperCase(); color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold }
                        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: hub.app.openFile(go.modelData.path) }
                    }
                }
                Item { visible: hub.home; width: 1; height: 10 }
            }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 4; color: Theme.mix(Theme.teal, Theme.nav, 0.1) }
        Repeater { model: 2; Rectangle { required property int index; x: index ? box.width - 2 : 0; width: 2; height: box.height; gradient: Gradient { GradientStop { position: 0; color: Theme.fade(Theme.teal, 0.15) } GradientStop { position: 1; color: Theme.fade(Theme.teal, 0.95) } } } }
        Rectangle { y: -5; width: parent.width; height: 2; color: Qt.rgba(0.72, 0.86, 1, 0.65) }
    }
    Row {
        id: links
        visible: !hub.home && hub.height >= 420 && !!hub.doc.info
        x: hub.cx; y: box.visible ? box.y + box.height + 12 : card.height + 14
        readonly property var acts: [["copyFile", "copy", qsTr("Copy the file")], ["star", "star", qsTr("Favorite", "document")], hub.app.paged && hub.doc.canEdit ? ["annotate", "marker", qsTr("Annotate")] : null, ["print", "print", qsTr("Print")], ["reveal", "folder", qsTr("Show in Files")]].filter(x => x)
        Repeater {
            model: links.acts
            Row {
                id: link
                required property var modelData
                required property int index
                DiamondLink { visible: link.index > 0; anchors.verticalCenter: parent.verticalCenter }
                Diamond { size: 30; icon: link.modelData[1]; tip: link.modelData[2]; onClicked: hub.app.actions.act(link.modelData[0]); Tip { shown: parent.hovered; text: parent.tip } }
            }
        }
    }
}
