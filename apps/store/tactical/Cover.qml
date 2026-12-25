import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Store home page: gold-framed Spotlight banner, POPULAR / NEW ARRIVALS tabs with offer-tile grid
// immediately below, followed by collections, tier-colored category tiles, and install-from-file strip.
Item {
    id: root
    required property var app

    readonly property var spots: app.homeData.featured || []
    property string featTab: "popular"
    readonly property var feedItems: featTab === "recent" ? (app.homeData.recent || []) : (app.homeData.popular || [])
    readonly property real side: width < 500 ? 10 : 24
    readonly property real gap: 14
    readonly property real availW: Math.max(100, width - 2 * side)
    readonly property int cols: Math.max(1, Math.floor((availW + gap) / (240 + gap)))
    readonly property real tileW: (availW - (cols - 1) * gap) / cols
    readonly property real tileH: tileW < 200 ? 136 : 172
    readonly property int colCols: Math.max(1, Math.min(3, Math.floor((availW + gap) / (320 + gap))))
    readonly property int catCols: Math.max(2, Math.min(5, Math.floor((availW + 10) / 190)))
    readonly property var cats: (app.homeData.categories || []).filter(c => c.total > 0)

    function cellX(i, n, w, g) { return Math.round((i % n) * (w + g) / n); }
    function cellW(i, n, w, g) { return Math.round(((i % n) + 1) * (w + g) / n) - cellX(i, n, w, g) - g; }
    function gridH(count, n, rowH, g) { const rows = Math.ceil(count / n); return rows > 0 ? rows * rowH + (rows - 1) * g : 0; }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.implicitHeight + 48
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 5000
        clip: true

        Column {
            id: body
            x: root.side
            y: 18
            width: root.availW
            spacing: 22

            // ── Open collection view ──
            Column {
                readonly property var colItems: root.app.activeCollection ? (root.app.activeCollection.items || []) : []
                visible: !!root.app.activeCollection
                width: parent.width
                spacing: 14
                SectionHead {
                    width: parent.width
                    title: root.app.activeCollection ? root.app.activeCollection.title.toUpperCase() : ""
                    extra: Format.plural(parent.colItems.length, qsTr("app").toUpperCase(), qsTr("apps").toUpperCase())
                }
                Text {
                    visible: !!root.app.activeCollection && !!root.app.activeCollection.subtitle
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: root.app.activeCollection ? root.app.activeCollection.subtitle : ""
                    color: Theme.creamA(0.7)
                    font.family: Theme.ui
                    font.pixelSize: 13
                }
                Item {
                    width: parent.width
                    height: root.gridH(parent.colItems.length, root.cols, root.tileH, root.gap)
                    Repeater {
                        model: parent.parent.colItems
                        AppTile {
                            required property var modelData
                            required property int index
                            x: root.cellX(index, root.cols, parent.width, root.gap)
                            y: Math.floor(index / root.cols) * (root.tileH + root.gap)
                            width: root.cellW(index, root.cols, parent.width, root.gap)
                            height: root.tileH
                            app: root.app
                            item: modelData
                            onClicked: root.app.openApp(modelData)
                        }
                    }
                }
            }

            // ── Main home page ──
            Column {
                visible: !root.app.activeCollection
                width: parent.width
                spacing: 16

                // 1. Spotlight hero banner
                Spotlight {
                    id: banner
                    visible: root.spots.length > 0
                    width: parent.width
                    height: narrowB ? Math.max(stackedHeight, 260) : Math.max(300, Math.min(440, root.height * 0.5))
                    app: root.app
                    spots: root.spots
                }

                // 2. Popular / New arrivals tabs + offer-tile grid directly beneath the banner
                Column {
                    visible: (root.app.homeData.popular || []).length > 0 || (root.app.homeData.recent || []).length > 0
                    width: parent.width
                    spacing: 12
                    SectionTabs {
                        width: parent.width
                        tabs: [
                            { key: "popular", name: (root.app.homeData.offline ? qsTr("Verified") : qsTr("Popular")).toUpperCase() },
                            { key: "recent", name: qsTr("New arrivals").toUpperCase() }
                        ]
                        current: root.featTab
                        onPick: k => root.featTab = k
                    }
                    Item {
                        width: parent.width
                        height: root.gridH(Math.min(15, root.feedItems.length), root.cols, root.tileH, root.gap)
                        Repeater {
                            model: root.feedItems.slice(0, 15)
                            AppTile {
                                required property var modelData
                                required property int index
                                x: root.cellX(index, root.cols, parent.width, root.gap)
                                y: Math.floor(index / root.cols) * (root.tileH + root.gap)
                                width: root.cellW(index, root.cols, parent.width, root.gap)
                                height: root.tileH
                                app: root.app
                                item: modelData
                                onClicked: root.app.openApp(modelData)
                            }
                        }
                    }
                }

                Item { width: 1; height: 4 }

                // 3. Curated collections
                Column {
                    readonly property var colsList: root.app.homeData.collections || []
                    visible: colsList.length > 0
                    width: parent.width
                    spacing: 12
                    SectionHead {
                        width: parent.width
                        title: qsTr("Collections").toUpperCase()
                        extra: String(parent.colsList.length)
                    }
                    Item {
                        width: parent.width
                        height: root.gridH(parent.colsList.length, root.colCols, 118, root.gap)
                        Repeater {
                            model: parent.parent.colsList
                            Rectangle {
                                id: cCard
                                required property var modelData
                                required property int index
                                readonly property color acc: modelData.accent === "teal" ? Theme.teal
                                    : modelData.accent === "violet" ? Theme.violet
                                    : modelData.accent === "gold" ? Theme.gold
                                    : Theme.red
                                x: root.cellX(index, root.colCols, parent.width, root.gap)
                                y: Math.floor(index / root.colCols) * (118 + root.gap)
                                width: root.cellW(index, root.colCols, parent.width, root.gap)
                                height: 118
                                color: cMa.containsMouse ? Theme.mix(Theme.panel, acc, 0.14) : Theme.navA(0.6)
                                border.width: cMa.containsMouse ? 2 : 1
                                border.color: cMa.containsMouse ? ST.tealHi(Theme) : Theme.lineA(0.12)
                                Rectangle { width: 4; height: parent.height; color: cCard.acc }
                                MouseArea { id: cMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openCollection(cCard.modelData) }
                                Column {
                                    anchors.fill: parent
                                    anchors.leftMargin: 16; anchors.rightMargin: 12; anchors.topMargin: 12; anchors.bottomMargin: 12
                                    spacing: 6
                                    Text { width: parent.width; elide: Text.ElideRight; text: cCard.modelData.title.toUpperCase(); color: Theme.cream; font.family: Theme.display; font.pixelSize: 22 }
                                    Text { width: parent.width; elide: Text.ElideRight; text: cCard.modelData.subtitle; color: Theme.creamA(0.65); font.family: Theme.ui; font.pixelSize: 12 }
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

                Item { width: 1; height: 4 }

                // 4. Categories (tier-gradient buttons)
                Column {
                    visible: root.cats.length > 0
                    width: parent.width
                    spacing: 12
                    SectionHead { width: parent.width; title: qsTr("Categories").toUpperCase() }
                    Item {
                        width: parent.width
                        height: root.gridH(root.cats.length, root.catCols, 48, 10)
                        Repeater {
                            model: root.cats
                            Item {
                                id: kTile
                                required property var modelData
                                required property int index
                                readonly property var tier: ST.tierOf(modelData.key, Theme)
                                x: root.cellX(index, root.catCols, parent.width, 10)
                                y: Math.floor(index / root.catCols) * 58
                                width: root.cellW(index, root.catCols, parent.width, 10)
                                height: 48
                                Rectangle {
                                    anchors.fill: parent
                                    gradient: Gradient {
                                        orientation: Gradient.Horizontal
                                        GradientStop { position: 0; color: kTile.tier[0] }
                                        GradientStop { position: 1; color: kTile.tier[1] }
                                    }
                                    opacity: kMa.containsMouse ? 1 : 0.75
                                }
                                Shape {
                                    anchors.fill: parent; clip: true
                                    ShapePath {
                                        strokeWidth: -1; fillColor: Qt.rgba(1, 1, 1, 0.04)
                                        PathSvg { path: "M" + kTile.width * 0.55 + " 0 H" + kTile.width * 0.7 + " L" + kTile.width * 0.6 + " " + kTile.height + " H" + kTile.width * 0.45 + " Z" }
                                    }
                                }
                                Rectangle { width: 3; height: parent.height; color: kTile.tier[2] }
                                Text {
                                    x: 16; anchors.verticalCenter: parent.verticalCenter
                                    width: Math.max(40, parent.width - 32 - kNum.width)
                                    elide: Text.ElideRight
                                    text: kTile.modelData.name.toUpperCase()
                                    color: Theme.cream
                                    font.family: Theme.ui
                                    font.pixelSize: 14
                                    font.weight: Font.DemiBold
                                    font.letterSpacing: 0.6
                                }
                                Text {
                                    id: kNum
                                    visible: kTile.width >= 150
                                    anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                                    text: String(kTile.modelData.total)
                                    color: Theme.creamA(0.6)
                                    font.family: Theme.ui
                                    font.pixelSize: 12
                                    font.weight: Font.Bold
                                }
                                Rectangle {
                                    anchors.fill: parent; color: "transparent"
                                    border.width: 1
                                    border.color: kMa.containsMouse ? ST.tealHi(Theme) : Theme.lineA(0.12)
                                }
                                MouseArea {
                                    id: kMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                    onClicked: { root.app.go("explore"); root.app.pickCategory(kTile.modelData.key); }
                                }
                            }
                        }
                    }
                }

                Item { width: 1; height: 4 }

                // 5. Install from local file
                SourceNote {
                    width: parent.width
                    title: qsTr("Install from file").toUpperCase()
                    body: qsTr("Compatible with .AppImage, .flatpakref, and .flatpak. Drop an .exe, .deb, or .rpm to see alternatives.")
                    buttonText: qsTr("Choose file").toUpperCase()
                    buttonIcon: "download"
                    buttonDark: true
                    onActivated: root.app.chooseFile()
                }
            }
        }
    }

    Column {
        visible: root.app.ready && root.app.homeLoaded && (root.app.homeData.popular || []).length === 0 && (root.app.homeData.collections || []).length === 0
        anchors.centerIn: parent
        width: Math.min(460, parent.width - 2 * root.side)
        spacing: 16
        EmptyPage {
            width: parent.width
            title: qsTr("Catalog missing").toUpperCase()
            line: qsTr("Downloads once so you can browse and search even offline.")
        }
        CreamButton {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 240; height: 48
            icon: "download"
            text: qsTr("Refresh catalog").toUpperCase()
            onClicked: root.app.syncCatalog(true)
        }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
