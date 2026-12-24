import QtQuick
import QtQuick.Shapes
import Nakar.Parts

// Summary, like the competitive panel: document type, progress, and main action; below, metadata and
// secondary actions as diamonds.
Item {
    id: hub
    required property var app
    property string sortName: ""
    property int page: 0
    readonly property var doc: app.doc
    readonly property var i: doc.info || ({})
    readonly property bool home: app.mode === "home"
    readonly property color tint: Kinds.tint("doc", home ? "pdf" : Format.ext(doc.file))
    readonly property int opened: { const t = new Date(); t.setHours(0, 0, 0, 0); return app.listing.all.filter(e => e.used >= t.getTime()).length; }
    readonly property bool paged: app.paged && doc.pages > 1
    readonly property real share: home ? opened / Math.max(1, app.listing.all.length) : paged ? (page + 1) / doc.pages : 0
    readonly property var facts: home ? [] : [i.title ? ["TÍTULO", i.title] : null, i.author ? ["AUTOR", i.author] : null, app.paged ? ["PÁGINAS", doc.pages] : app.sheeted ? ["HOJAS", (i.sheets || []).length] : null,
        i.sizes && i.sizes[0] ? ["TAMAÑO", Math.round(i.sizes[0][0] / 72 * 25.4) + " × " + Math.round(i.sizes[0][1] / 72 * 25.4) + " mm"] : null, i.size ? ["PESO", Format.human(i.size)] : null, i.modified ? ["CAMBIADO", Format.when(i.modified)] : null, doc.notes.length ? ["NOTAS", doc.notes.length] : null].filter(x => x)
    readonly property real cw: Math.round(width * 0.9)

    Rectangle {
        id: card
        anchors.horizontalCenter: parent.horizontalCenter; width: hub.cw; height: Math.min(Math.max(hub.height * 0.6, 210), 370)
        border.width: 1; border.color: Theme.creamA(0.22)
        gradient: Gradient { GradientStop { position: 0; color: Theme.mix(Theme.nav, hub.tint, 0.85) } GradientStop { position: 0.5; color: Theme.mix(Theme.nav, hub.tint, 0.42) } GradientStop { position: 1; color: Theme.mix(Theme.nav, hub.tint, 0.12) } }
        Shape {
            anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
            ShapePath { strokeWidth: 1.3; strokeColor: Qt.rgba(0.92, 0.94, 1, 0.5); fillColor: "transparent"; PathSvg { readonly property real w: card.width; readonly property real a: card.height * 0.17; readonly property real b: card.height * 0.78; path: "M5 " + (a - 9) + " L14 " + a + " V" + b + " L5 " + (b + 9) + " M" + (w - 5) + " " + (a - 9) + " L" + (w - 14) + " " + a + " V" + b + " L" + (w - 5) + " " + (b + 9) } }
        }
        Column {
            id: mid
            readonly property real k: Math.min(1, (card.height - 70) / Math.max(1, height))
            visible: k > 0.45; scale: k; transformOrigin: Item.Top
            anchors.horizontalCenter: parent.horizontalCenter; y: 18; width: parent.width - 56; spacing: 10
            Item {
                anchors.horizontalCenter: parent.horizontalCenter; width: 128; height: 128
                Rectangle { anchors.fill: parent; radius: 64; color: "#d6d6dc" }
                Rectangle { anchors.fill: parent; anchors.margins: 8; radius: 56; color: "transparent"; border.width: 1; border.color: Qt.rgba(0, 0, 0, 0.14) }
                VIcon { visible: hub.home; anchors.centerIn: parent; name: "mark"; size: 58; color: Theme.nav }
                Title { visible: !hub.home; anchors.centerIn: parent; anchors.verticalCenterOffset: 3; text: (Format.ext(hub.doc.file) || "txt").toUpperCase(); size: text.length > 3 ? 38 : 48; color: Theme.nav }
            }
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; lineHeight: 0.85; text: hub.home ? "DOCUMENTOS" : hub.sortName.toUpperCase(); size: 38; color: Theme.white }
            Item {
                visible: hub.home ? hub.app.listing.all.length > 0 : hub.paged
                width: parent.width; height: 30
                Text { anchors.horizontalCenter: parent.horizontalCenter; text: hub.home ? "ABIERTOS HOY: " + hub.opened + " DE " + hub.app.listing.all.length : "PÁGINA " + (hub.page + 1) + " DE " + hub.doc.pages; color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8 }
                Rectangle { y: 23; width: 6; height: 4; color: Theme.cream } Rectangle { x: parent.width - 6; y: 23; width: 6; height: 4; color: Theme.cream }
                Rectangle { x: 12; y: 24; width: parent.width - 24; height: 2; color: Theme.creamA(0.25); Rectangle { width: parent.width * hub.share; height: 2; color: Theme.white } }
            }
        }
        Rectangle {
            anchors.bottom: parent.bottom; anchors.bottomMargin: 4; x: 4; width: parent.width - 8; height: 38; color: main.containsMouse ? Qt.lighter(Theme.red, 1.12) : Theme.red
            Text { anchors.centerIn: parent; text: hub.home ? "ABRIR UN DOCUMENTO" : hub.app.dirty ? "GUARDAR" : hub.app.doc.sort === "slides" ? "PRESENTAR" : "MOSTRAR EN COLECCIÓN"; color: Theme.white; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Bold; font.letterSpacing: 0.6 }
            MouseArea { id: main; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: hub.app.actions.act(hub.home ? "pick" : hub.app.dirty ? "save" : hub.app.doc.sort === "slides" ? "show" : "reveal") }
        }
    }
    Text { id: cap; visible: box.visible; x: card.x; y: card.height + 14; text: hub.home ? "SEGUIR LEYENDO" : "DETALLES"; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1 }
    Rectangle {
        id: box
        visible: height > 60 && (hub.home ? hub.app.listing.reading.length > 0 : hub.facts.length > 0)
        x: card.x; y: cap.y + 18; width: hub.cw; height: Math.min(list.implicitHeight + 24, hub.height - y - (links.visible ? 46 : 0)); clip: true
        color: Theme.navA(0.75); border.width: 1; border.color: Theme.creamA(0.12)
        Rectangle { width: parent.width; height: 2; color: Theme.creamA(0.5) } Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 2; color: Theme.teal }
        Column {
            id: list
            x: 12; y: 12; width: parent.width - 24; spacing: 6
            Repeater {
                model: hub.facts
                Item { required property var modelData; width: list.width; height: 17
                    Text { text: modelData[0]; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.6 }
                    Text { x: 78; width: parent.width - x; elide: Text.ElideRight; textFormat: Text.PlainText; text: modelData[1]; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold } }
            }
            Repeater {
                model: hub.home ? hub.app.listing.reading.slice(0, 4) : []
                Item { id: go; required property var modelData; width: list.width; height: 34
                    Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: Format.stem(go.modelData.name); color: over.containsMouse ? Theme.teal : Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
                    Text { y: 17; text: "PÁGINA " + (go.modelData.page + 1) + " DE " + go.modelData.of; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: hub.app.openFile(go.modelData.path) } }
            }
        }
    }
    Row {
        id: links
        visible: !hub.home && hub.height >= 420 && !!hub.doc.info
        anchors.horizontalCenter: parent.horizontalCenter; y: box.visible ? box.y + box.height + 12 : card.height + 14
        readonly property var acts: [["copyFile", "copy", "Copiar el archivo"], ["star", "star", "Favorito"], hub.app.paged && hub.doc.canEdit ? ["annotate", "marker", "Anotar"] : null, ["print", "print", "Imprimir"], ["reveal", "folder", "Mostrar en Colección"]].filter(x => x)
        Repeater {
            model: links.acts
            Row {
                id: link
                required property var modelData
                required property int index
                DiamondLink { visible: link.index > 0; anchors.verticalCenter: parent.verticalCenter }
                Diamond { icon: link.modelData[1]; tip: link.modelData[2]; onClicked: hub.app.actions.act(link.modelData[0]) }
            }
        }
    }
}
