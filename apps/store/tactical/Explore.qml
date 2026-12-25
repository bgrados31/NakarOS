import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "StoreTheme.js" as ST

// Browse categories: tier-gradient CategoryBar grid, section title with count, source/sort tabs,
// and virtualized 5-column AppTile grid.
Item {
    id: root
    required property var app
    readonly property real side: width < 500 ? 10 : 24
    readonly property real gap: 14
    readonly property real availW: Math.max(100, width - 2 * side)
    readonly property int cols: Math.max(1, Math.floor((availW + gap) / (240 + gap)))
    readonly property real tileW: (availW - (cols - 1) * gap) / cols
    readonly property real tileH: tileW < 200 ? 136 : 172
    readonly property int catCols: Math.max(2, Math.min(5, Math.floor((availW + 10) / 190)))
    readonly property real catBtnW: (availW - (catCols - 1) * 10) / catCols
    readonly property var catCountMap: {
        const m = {};
        (app.homeData.categories || []).forEach(c => m[c.key] = c.total);
        m.all = app.homeData.totalCatalog || 0;
        return m;
    }

    GridView {
        id: grid
        x: root.side
        y: 0
        width: root.availW + root.gap
        height: parent.height
        bottomMargin: 30
        cellWidth: root.tileW + root.gap
        cellHeight: root.tileH + root.gap
        cacheBuffer: 600
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 5000
        clip: true
        model: root.app.catItems

        property real prevOriginY: 0
        onOriginYChanged: {
            if (Math.abs(contentY - prevOriginY) < 4 || contentY < originY) contentY = originY;
            prevOriginY = originY;
        }
        Component.onCompleted: { prevOriginY = originY; contentY = originY; }

        onContentYChanged: {
            if (contentHeight > 0 && contentY + height > contentHeight - 500) root.app.loadMoreCategory();
        }

        header: Column {
            width: root.availW
            topPadding: 18
            bottomPadding: 14
            spacing: 14

            // Multi-column category buttons styled by edition tier
            Grid {
                columns: root.catCols
                spacing: 10
                Repeater {
                    model: Menus.categories
                    delegate: Item {
                        id: btn
                        required property var modelData
                        readonly property bool on: root.app.catKey === modelData.key
                        readonly property var tier: ST.tierOf(modelData.key, Theme)
                        readonly property int cnt: root.catCountMap[modelData.key] || 0
                        width: root.catBtnW
                        height: 48
                        Rectangle {
                            anchors.fill: parent
                            gradient: Gradient {
                                orientation: Gradient.Horizontal
                                GradientStop { position: 0; color: btn.tier[0] }
                                GradientStop { position: 1; color: btn.tier[1] }
                            }
                            opacity: btn.on || bm.containsMouse ? 1 : 0.7
                        }
                        Shape {
                            anchors.fill: parent; clip: true
                            ShapePath {
                                strokeWidth: -1; fillColor: Qt.rgba(1, 1, 1, 0.04)
                                PathSvg { path: "M" + btn.width * 0.55 + " 0 H" + btn.width * 0.7 + " L" + btn.width * 0.6 + " " + btn.height + " H" + btn.width * 0.45 + " Z" }
                            }
                        }
                        Rectangle { width: 3; height: parent.height; color: btn.tier[2] }
                        Text {
                            x: 16; anchors.verticalCenter: parent.verticalCenter
                            width: Math.max(40, parent.width - 32 - countTxt.width)
                            elide: Text.ElideRight
                            text: btn.modelData.name.toUpperCase()
                            color: Theme.cream
                            font.family: Theme.ui
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            font.letterSpacing: 0.6
                        }
                        Text {
                            id: countTxt
                            visible: root.catBtnW >= 150 && btn.cnt > 0
                            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                            text: String(btn.cnt)
                            color: Theme.creamA(0.6)
                            font.family: Theme.ui
                            font.pixelSize: 12
                            font.weight: Font.Bold
                        }
                        Rectangle {
                            anchors.fill: parent; color: "transparent"
                            border.width: btn.on ? 2 : 1
                            border.color: btn.on ? ST.tealHi(Theme) : Theme.lineA(bm.containsMouse ? 0.5 : 0.12)
                        }
                        MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.pickCategory(btn.modelData.key) }
                    }
                }
            }

            // Chosen category title + total count in gold
            SectionHead {
                width: parent.width
                title: Menus.nameOf(root.app.catKey).toUpperCase()
                extra: root.app.catTotal > 0 ? String(root.app.catTotal) : ""
            }

            // Source tabs + sort and verified controls
            Flow {
                width: parent.width
                spacing: 16
                SectionTabs {
                    width: Math.min(parent.width, 320)
                    tabs: [
                        { key: "flathub", name: "FLATHUB" },
                        { key: "nix", name: "NIX" },
                        { key: "all", name: qsTr("All", "source").toUpperCase() }
                    ]
                    current: root.app.catOrigin
                    onPick: k => root.app.setCatOrigin(k)
                }
                Row {
                    height: 40
                    spacing: 6
                    Repeater {
                        model: Menus.categoryOrder
                        delegate: Rectangle {
                            id: sBtn
                            required property var modelData
                            readonly property bool on: root.app.catSort === modelData.id
                            anchors.verticalCenter: parent.verticalCenter
                            width: sLbl.implicitWidth + 18; height: 28
                            color: on ? Theme.creamA(0.14) : sMa.containsMouse ? Theme.creamA(0.08) : "transparent"
                            border.width: 1
                            border.color: on ? Theme.teal : Theme.lineA(0.16)
                            Text {
                                id: sLbl; anchors.centerIn: parent
                                text: sBtn.modelData.label.toUpperCase()
                                color: sBtn.on ? Theme.white : Theme.creamA(0.65)
                                font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                            }
                            MouseArea { id: sMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.setCatSort(sBtn.modelData.id) }
                        }
                    }
                }
                Item {
                    visible: root.app.catOrigin !== "nix"
                    width: vBox.width; height: 40
                    Rectangle {
                        id: vBox
                        anchors.verticalCenter: parent.verticalCenter
                        width: vRow.implicitWidth + 20; height: 28
                        color: root.app.catVerified ? Theme.fade(Theme.teal, 0.16) : vMa.containsMouse ? Theme.creamA(0.08) : "transparent"
                        border.width: 1
                        border.color: root.app.catVerified ? Theme.teal : Theme.lineA(0.2)
                        Row {
                            id: vRow; anchors.centerIn: parent; spacing: 6
                            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 12; color: root.app.catVerified ? Theme.teal : Theme.creamA(0.7) }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: qsTr("Verified only").toUpperCase()
                                color: root.app.catVerified ? Theme.teal : Theme.creamA(0.75)
                                font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                            }
                        }
                        MouseArea { id: vMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.toggleCatVerified() }
                    }
                }
            }

            SourceNote {
                visible: root.app.catOrigin === "nix"
                width: parent.width
                accentColor: Theme.violet
                title: qsTr("Terminal apps (Nix)").toUpperCase()
                body: qsTr("Installed in your user profile without administrator access or permission sandboxing. Non-free or insecure packages ask separately.")
            }
        }

        delegate: Item {
            required property var modelData
            width: grid.cellWidth
            height: grid.cellHeight
            AppTile {
                width: root.tileW
                height: root.tileH
                app: root.app
                item: modelData
                onClicked: root.app.openApp(modelData)
            }
        }
    }

    EmptyPage {
        visible: !root.app.catLoading && root.app.ready && root.app.catItems.length === 0
        anchors.centerIn: parent
        width: Math.min(440, parent.width - 2 * root.side)
        title: qsTr("No results").toUpperCase()
        line: qsTr("Try another category or clear the filter.")
    }

    ScrollBar { target: grid; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
