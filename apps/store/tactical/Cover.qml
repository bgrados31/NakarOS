import QtQuick
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS

// Angular home page: gold-framed featured item (no continuous timer), collections, categories, and featured grid.
Item {
    id: root
    required property var app

    readonly property var spots: app.homeData.featured || []
    property int spotIdx: 0
    readonly property var feat: spots.length ? spots[Math.min(spotIdx, spots.length - 1)] : null
    readonly property int cols: width >= 1160 ? 4 : width >= 820 ? 3 : width >= 460 ? 2 : 1
    readonly property int colCols: width >= 1060 ? 3 : width >= 620 ? 2 : 1
    readonly property int catCols: width >= 1160 ? 5 : width >= 820 ? 4 : width >= 540 ? 3 : 2
    readonly property var cats: (app.homeData.categories || []).filter(c => c.total > 0)

    function cellX(i, n, w) { return Math.round((i % n) * (w + Theme.gutter) / n); }
    function cellW(i, n, w) { return Math.round(((i % n) + 1) * (w + Theme.gutter) / n) - cellX(i, n, w) - Theme.gutter; }
    function gridH(count, n, rowH) { const rows = Math.ceil(count / n); return rows > 0 ? rows * rowH + (rows - 1) * Theme.gutter : 0; }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.implicitHeight + 32
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        Column {
            id: body
            x: Theme.rim; y: Theme.rim
            width: flick.width - 2 * Theme.rim
            spacing: 24

            // ── Open collection view ──
            Column {
                readonly property var colItems: root.app.activeCollection ? (root.app.activeCollection.items || []) : []
                visible: !!root.app.activeCollection
                width: parent.width; spacing: 12
                SectionTitle {
                    width: parent.width
                    text: root.app.activeCollection ? root.app.activeCollection.title.toUpperCase() : ""
                    note: Format.plural(parent.colItems.length, "PROGRAMA", "PROGRAMAS")
                }
                Text {
                    visible: !!root.app.activeCollection && !!root.app.activeCollection.subtitle
                    width: parent.width; wrapMode: Text.Wrap; horizontalAlignment: Text.AlignHCenter
                    text: root.app.activeCollection ? root.app.activeCollection.subtitle : ""
                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
                }
                Item {
                    width: parent.width; height: root.gridH(parent.colItems.length, root.cols, 184)
                    Repeater {
                        model: parent.parent.colItems
                        AppTile {
                            required property var modelData
                            required property int index
                            x: root.cellX(index, root.cols, parent.width)
                            y: Math.floor(index / root.cols) * (184 + Theme.gutter)
                            width: root.cellW(index, root.cols, parent.width); height: 184
                            app: root.app; item: modelData
                            onClicked: root.app.openApp(modelData)
                        }
                    }
                }
            }

            // ── Portada principal ──
            Column {
                visible: !root.app.activeCollection
                width: parent.width; spacing: 24

                // 1. FeatureBanner-style highlight with gold frame (manual switching, 0 % CPU while idle)
                FeatureBanner {
                    visible: !!root.feat
                    width: parent.width
                    height: stacked ? stackedHeight : Math.min(340, Math.max(240, Math.round(root.height * 0.44)))
                    filled: !!root.feat
                    eyebrow: "DESTACADO"
                    date: root.feat && root.feat.verified ? "VERIFICADA" : ""
                    title: root.feat ? root.feat.name.toUpperCase() : ""
                    kind: root.feat ? (root.feat.nameCategory || "").toUpperCase() : ""
                    detail: root.feat && root.feat.popularity > 0 ? ("%1 ESTE MES".arg(FS.shortNum(root.feat.popularity).toUpperCase())) : ""
                    tag: root.feat ? (root.app.updatesMap[root.feat.id] ? "ACTUALIZACIÓN" : root.app.installedMap[root.feat.id] ? "EN TUS PROGRAMAS" : root.feat.verified ? "VERIFICADA" : "") : ""
                    blurb: root.feat ? (root.feat.summary || "") : ""
                    readonly property var act: root.feat ? root.app.actionState(root.feat) : ({ label: "INSTALAR", icon: "download" })
                    action: (act.label || "INSTALAR").toUpperCase()
                    actionShort: action
                    actionIcon: act.icon || "download"
                    actionRing: false
                    sideIcon: "eye"
                    tabs: root.spots.map(a => a.name.toUpperCase())
                    pick: root.spotIdx
                    progress: 1
                    onOpened: if (root.feat) root.app.primaryAction(root.feat)
                    onSideClicked: if (root.feat) root.app.openApp(root.feat)
                    onChosen: i => root.spotIdx = i

                    AppArt {
                        anchors.fill: parent
                        opacity: status === Image.Ready ? 1 : 0
                        app: root.app
                        sourceUrl: root.feat ? (root.feat.capture || "") : ""
                        decodeWidth: 1000; fillMode: Image.PreserveAspectCrop
                    }
                }

                // 2. Useful collections
                Column {
                    readonly property var colsList: root.app.homeData.collections || []
                    visible: colsList.length > 0
                    width: parent.width; spacing: 12
                    SectionTitle { width: parent.width; text: "COLECCIONES"; note: "PARA EMPEZAR" }
                    Item {
                        width: parent.width; height: root.gridH(parent.colsList.length, root.colCols, 120)
                        Repeater {
                            model: parent.parent.colsList
                            Rectangle {
                                id: cCard
                                required property var modelData
                                required property int index
                                readonly property color acc: modelData.accent === "teal" ? Theme.teal : modelData.accent === "violet" ? Theme.violet : modelData.accent === "gold" ? Theme.gold : Theme.red
                                x: root.cellX(index, root.colCols, parent.width)
                                y: Math.floor(index / root.colCols) * (120 + Theme.gutter)
                                width: root.cellW(index, root.colCols, parent.width); height: 120
                                color: cMa.containsMouse ? Theme.mix(Theme.panel, acc, 0.14) : Theme.panel
                                border.width: cMa.containsMouse ? 2 : 1
                                border.color: cMa.containsMouse ? Theme.teal : Theme.lineA(0.16)
                                Rectangle { width: 4; height: parent.height; color: cCard.acc }
                                MouseArea { id: cMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openCollection(cCard.modelData) }
                                Column {
                                    anchors.fill: parent; anchors.leftMargin: 16; anchors.rightMargin: 12; anchors.topMargin: 12; anchors.bottomMargin: 12; spacing: 8
                                    Text { width: parent.width; elide: Text.ElideRight; text: cCard.modelData.title.toUpperCase(); color: Theme.white; font.family: Theme.display; font.pixelSize: 22 }
                                    Text { width: parent.width; elide: Text.ElideRight; text: cCard.modelData.subtitle; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                                    Row {
                                        spacing: 8
                                        Repeater {
                                            model: (cCard.modelData.items || []).slice(0, Math.max(1, Math.floor((cCard.width - 28) / 36)))
                                            AppArt { required property var modelData; width: 28; height: 28; app: root.app; sourceUrl: modelData.icon || ""; fallbackText: modelData.name; diamondFallback: true }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // 3. By category
                Column {
                    visible: root.cats.length > 0
                    width: parent.width; spacing: 12
                    SectionTitle { width: parent.width; text: "POR SECCIONES" }
                    Item {
                        width: parent.width; height: root.gridH(root.cats.length, root.catCols, 48)
                        Repeater {
                            model: root.cats
                            Rectangle {
                                id: kTile
                                required property var modelData
                                required property int index
                                x: root.cellX(index, root.catCols, parent.width)
                                y: Math.floor(index / root.catCols) * (48 + Theme.gutter)
                                width: root.cellW(index, root.catCols, parent.width); height: 48
                                color: kMa.containsMouse ? Theme.mix(Theme.panel, Theme.teal, 0.12) : Theme.panel
                                border.width: 1; border.color: kMa.containsMouse ? Theme.teal : Theme.lineA(0.14)
                                MouseArea {
                                    id: kMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                    onClicked: { root.app.go("explore"); root.app.pickCategory(kTile.modelData.key); }
                                }
                                VIcon { id: kIc; x: 12; anchors.verticalCenter: parent.verticalCenter; name: kTile.modelData.icon || "grid"; size: 16; color: kMa.containsMouse ? Theme.teal : Theme.creamA(0.8) }
                                Text {
                                    anchors.left: kIc.right; anchors.leftMargin: 8; anchors.right: kNum.left; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
                                    elide: Text.ElideRight; text: kTile.modelData.name.toUpperCase()
                                    color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.6
                                }
                                Text {
                                    id: kNum; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                                    text: String(kTile.modelData.total)
                                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold
                                }
                            }
                        }
                    }
                }

                // 4. Picks / Popular
                Column {
                    readonly property var popList: (root.app.homeData.popular || []).slice(0, 12)
                    visible: popList.length > 0
                    width: parent.width; spacing: 12
                    SectionTitle {
                        width: parent.width
                        text: root.app.homeData.offline ? "VERIFICADOS" : "SELECCIÓN"
                        note: "PROGRAMAS POPULARES"
                    }
                    Item {
                        width: parent.width; height: root.gridH(parent.popList.length, root.cols, 184)
                        Repeater {
                            model: parent.parent.popList
                            AppTile {
                                required property var modelData
                                required property int index
                                x: root.cellX(index, root.cols, parent.width)
                                y: Math.floor(index / root.cols) * (184 + Theme.gutter)
                                width: root.cellW(index, root.cols, parent.width); height: 184
                                app: root.app; item: modelData
                                onClicked: root.app.openApp(modelData)
                            }
                        }
                    }
                }

                // 5. Install from file
                Rectangle {
                    width: parent.width; height: Math.max(64, fFlow.implicitHeight + 24)
                    color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.14)
                    Flow {
                        id: fFlow; anchors.fill: parent; anchors.margins: 12; spacing: 12
                        Column {
                            width: parent.width < 460 ? parent.width : Math.max(180, parent.width - fileBtn.width - 12); spacing: 4
                            Text { text: "INSTALAR DESDE UN ARCHIVO"; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1 }
                            Text { width: parent.width; wrapMode: Text.Wrap; text: "Compatible con .AppImage, .flatpakref y .flatpak. Si sueltas un .exe, .deb o .rpm te mostramos su alternativa."; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                        }
                        TextButton { id: fileBtn; text: "ELEGIR ARCHIVO…"; filled: true; onClicked: root.app.chooseFile() }
                    }
                }
            }
        }
    }

    Column {
        visible: root.app.ready && root.app.homeLoaded && (root.app.homeData.popular || []).length === 0 && (root.app.homeData.collections || []).length === 0
        anchors.centerIn: parent; width: Math.min(460, parent.width - 2 * Theme.rim); spacing: 16
        EmptyPage {
            width: parent.width
            title: "SIN CATÁLOGO LOCAL"
            line: "Se descarga una vez y después puedes buscar aunque no tengas internet."
        }
        TextButton { anchors.horizontalCenter: parent.horizontalCenter; text: "DESCARGAR CATÁLOGO"; filled: true; onClicked: root.app.syncCatalog(true) }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
