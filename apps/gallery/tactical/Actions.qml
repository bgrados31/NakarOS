import QtQuick
import Nakar.Parts

// Bottom left of the viewer, as the store's LEVELS and VARIANTS: ACCIONES as linked diamonds with a
// hover hint and, for a photo, ZOOM beside them; the folder's files as swatches (EN ESTA CARPETA) and a
// line of keys. A short window drops the keys (under 640 px) and then the actions and the zoom (under
// 520); the folder strip stays.
Column {
    id: panel
    required property var win
    required property var look            // the face: its dimensions
    required property var stage
    property real stripMax: w         // room for the swatches (up to the price box)
    readonly property real w: look.width - 2 * panel.look.margin
    // what is left for the ACCIONES diamonds once ZOOM is beside them
    readonly property real actsW: w - (zoomCol.visible ? zoomCol.width + 40 : 0)
    function center() { strip.positionViewAtIndex(win.index, ListView.Center); }
    spacing: 11

    Connections {
        target: panel.win
        function onIndexChanged() { strip.positionViewAtIndex(panel.win.index, ListView.Contain); }
    }

    Row {
        visible: !panel.look.shortWin
        spacing: 40
        Column {
            spacing: 11
            width: levels.implicitWidth * levels.scale     // the row is scaled: its room is the scaled one
            Heading { text: "ACCIONES" }
            Row {
                id: levels
                spacing: 0
                // crop and draw is the main button on the right; turning / flipping stays on R / H / V): the links
                // shrink first, then the whole row
                readonly property var acts: [
                    { icon: "card", name: "COPIAR (CTRL+C)", img: true, run: () => panel.win.copy() },
                    { icon: "play", name: "PRESENTACIÓN (P)", img: false, run: () => panel.win.startShow() },
                    { icon: "eye", name: "DATOS DE LA FOTO (I)", img: false, run: () => panel.win.toggleInfo() },
                    { icon: "star", name: "FAVORITA (D)", img: false, run: () => panel.win.toggleFav() },
                    { icon: "image", name: "PONER COMO FONDO (W)", img: false, ok: true, run: () => panel.win.setWallpaper() },
                    { icon: "folder", name: "MOSTRAR EN COLECCIÓN", img: false, run: () => panel.win.reveal() },
                    { icon: "trash", name: "BORRAR (SUPR)", img: false, run: () => panel.win.trash() }
                ]
                readonly property int n: acts.length
                readonly property real link: Math.max(4, Math.min(18, (panel.actsW - n * 35) / (n - 1)))
                scale: Math.min(1, panel.actsW / (n * 35 + (n - 1) * link)); transformOrigin: Item.TopLeft
                height: 35 * scale
                Repeater {
                    model: levels.acts
                    delegate: Row {
                        id: lv
                        required property var modelData
                        required property int index
                        Rectangle { visible: lv.index > 0; width: levels.link; height: 2; color: Theme.lineA(0.35); anchors.verticalCenter: parent.verticalCenter }
                        Diamond {
                            icon: lv.modelData.icon
                            enabled: !!panel.win.cur && (!lv.modelData.img || panel.win.isImage) && (!lv.modelData.ok || panel.win.readable)
                            on: (lv.modelData.icon === "card" && panel.win.copied) || (lv.modelData.icon === "star" && !!panel.win.cur && panel.win.isFav(panel.win.cur.path))
                            onHoveredChanged: panel.look.hint = hovered ? lv.modelData.name + (can ? "" : !panel.win.readable && lv.modelData.ok ? " · NO SE PUEDE ABRIR" : " · SOLO FOTOS")
                                                                      : (panel.look.hint.indexOf(lv.modelData.name) === 0 ? "" : panel.look.hint)
                            onClicked: lv.modelData.run()
                        }
                    }
                }
            }
        }
        // ZOOM, for a photo: − / + as linked diamonds, the percentage (100 % and back) and AJUSTAR
        Column {
            id: zoomCol
            visible: panel.win.isImage && panel.stage.ready
            spacing: 11
            Heading { text: "ZOOM" }
            ZoomControls { stage: panel.stage; look: panel.look; showFit: panel.w >= 440 }
        }
    }
    Text {
        visible: !panel.look.shortWin
        width: Math.min(360, panel.w); height: 12; elide: Text.ElideRight  // fixed size: a Column drops an empty (zero-width) Text, which moved the diamonds under the cursor
        text: panel.look.hint
        color: Theme.creamA(0.7)
        font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.DemiBold; font.letterSpacing: 1
    }
    Item { visible: !panel.look.shortWin; width: 1; height: 2 }
    Row {
        spacing: 14
        Heading { text: "EN ESTA CARPETA" }
        // the order, a click (or O) moves to the next
        TextLink {
            visible: panel.win.items.length > 1 && !panel.win.compact
            anchors.baseline: parent.children[0].baseline
            text: panel.win.orderNames[panel.win.order] + "  ▾"
            onClicked: panel.win.cycleOrder()
        }
        // favorites only (Shift+D), if the folder has any
        TextLink {
            visible: (panel.win.favHere > 0 || panel.win.onlyFavs) && !panel.win.compact
            anchors.baseline: parent.children[0].baseline
            text: (panel.win.onlyFavs ? "★ " : "☆ ") + "SOLO FAVORITAS"
            on: panel.win.onlyFavs
            onClicked: panel.win.toggleOnlyFavs()
        }
    }
    ListView {
        id: strip
        width: Math.max(42, Math.min(panel.win.items.length * 50 - 8, panel.stripMax))
        height: 42
        orientation: ListView.Horizontal
        spacing: 8
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: panel.win.items
        delegate: Item {
            id: sw
            required property var modelData
            required property int index
            readonly property bool on: index === panel.win.index
            width: 42; height: 42
            Rectangle { anchors.fill: parent; color: Theme.navA(0.6); border.width: sw.on ? 2 : 1; border.color: sw.on ? Theme.teal : swm.containsMouse ? Theme.lineA(0.7) : Theme.lineA(0.3) }
            Image {
                anchors.fill: parent; anchors.margins: sw.on ? 4 : 3
                source: panel.win.thumbFor(sw.modelData.path)
                sourceSize.width: 120
                fillMode: Image.PreserveAspectCrop
                asynchronous: true; cache: true
            }
            VIcon {
                visible: panel.win.isFav(sw.modelData.path)
                x: parent.width - 15; y: 3; name: "star"; size: 12; color: Theme.gold
            }
            Rectangle {
                visible: sw.modelData.video
                x: 4; y: 4; width: 14; height: 14; color: Theme.navA(0.8)
                VIcon { anchors.centerIn: parent; name: "play"; size: 7; color: Theme.cream }
            }
            MouseArea { id: swm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: panel.win.index = sw.index }
        }
    }
    Text {
        visible: !panel.look.narrow && !panel.look.lowWin     // narrow: the small price box sits beside the strip
        width: Math.min(implicitWidth, panel.w); elide: Text.ElideRight
        text: panel.win.isShot ? "← / → otra captura · rueda: zoom · E: recortar y dibujar · F2: nombre · F: pantalla completa"
            : panel.win.isImage ? "← / → otro archivo · rueda: zoom · doble clic: 100 % · R: girar · H: voltear · P: presentación · I: datos · D: favorita · F2: nombre · F: pantalla completa"
                               : "← / → otro archivo · espacio: pausa · M: silencio · F: pantalla completa"
        color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 10
    }
}
