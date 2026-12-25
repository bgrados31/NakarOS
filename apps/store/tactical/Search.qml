import QtQuick
import Nakar.Parts
import ".."
import "StoreTheme.js" as ST

// Search results: SectionHead with result count, SectionTabs (ALL / FLATHUB / NIX), verified filter,
// typo correction, Windows equivalence SourceNote with CreamButton, and 5-column AppTile grid.
Item {
    id: root
    required property var app
    readonly property var res: app.searchRes || ({ items: [], total: 0, nixTotal: 0 })
    readonly property real side: width < 500 ? 10 : 24
    readonly property real gap: 14
    readonly property real availW: Math.max(100, width - 2 * side)
    readonly property int cols: Math.max(1, Math.floor((availW + gap) / (240 + gap)))
    readonly property real tileW: (availW - (cols - 1) * gap) / cols
    readonly property real tileH: tileW < 200 ? 136 : 172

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
        model: root.res.items || []

        property real prevOriginY: 0
        function pinTop() { contentY = originY; prevOriginY = originY; }
        onOriginYChanged: {
            if (!dragging && !flicking && Math.abs(contentY - prevOriginY) < 4) contentY = originY;
            else if (contentY > originY && prevOriginY === 0) contentY = originY;
            prevOriginY = originY;
        }
        Component.onCompleted: Qt.callLater(pinTop)
        Connections { target: root.app; function onSearchResChanged() { Qt.callLater(grid.pinTop); } }

        header: Column {
            width: root.availW
            spacing: 8
            bottomPadding: 14

            Item {
                width: parent.width
                height: 64
                SectionHead {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    title: qsTr("Results").toUpperCase()
                    extra: root.app.searchLoading ? qsTr("Searching…").toUpperCase()
                        : (root.res.total || 0) > 0 ? String(root.res.total) : ""
                }
            }

            Row {
                width: parent.width
                spacing: 14
                SectionTabs {
                    width: Math.max(120, parent.width - (verBtn.visible ? verBtn.width + 14 : 0))
                    tabs: [
                        { key: "all", name: qsTr("All", "source").toUpperCase() },
                        { key: "flathub", name: "FLATHUB" },
                        { key: "nix", name: (root.res.nixTotal || 0) > 0 ? "NIX  " + root.res.nixTotal : "NIX" }
                    ]
                    current: root.app.searchOrigin
                    onPick: k => root.app.setSearchOrigin(k)
                }
                Rectangle {
                    id: verBtn
                    visible: root.app.searchOrigin !== "nix" && root.availW >= 420
                    anchors.verticalCenter: parent.verticalCenter
                    width: vRow.implicitWidth + 18
                    height: 28
                    color: root.app.searchVerified ? Theme.fade(Theme.teal, 0.16) : vMa.containsMouse ? Theme.creamA(0.08) : "transparent"
                    border.width: 1
                    border.color: root.app.searchVerified ? Theme.teal : Theme.lineA(0.2)
                    Row {
                        id: vRow; anchors.centerIn: parent; spacing: 6
                        VIcon { anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 12; color: root.app.searchVerified ? Theme.teal : Theme.creamA(0.7) }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: qsTr("Verified").toUpperCase()
                            color: root.app.searchVerified ? Theme.teal : Theme.creamA(0.75)
                            font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                        }
                    }
                    MouseArea { id: vMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.toggleSearchVerified() }
                }
            }

            Text {
                visible: !!root.res.corrected
                text: "%1: «%2»".arg(qsTr("Showing results for").toUpperCase()).arg((root.res.corrected || "").toUpperCase())
                color: Theme.gold
                font.family: Theme.ui
                font.pixelSize: 12
                font.weight: Font.Bold
                font.letterSpacing: 0.8
            }

            // Windows equivalent notice styled as SourceNote
            SourceNote {
                visible: !!root.res.equivalence
                width: parent.width
                accentColor: Theme.teal
                title: root.res.equivalence ? "%1: %2".arg(qsTr("Alternative to").toUpperCase()).arg(root.res.equivalence.title.toUpperCase()) : ""
                body: root.res.equivalence ? (root.res.equivalence.explanation || "") : ""
                buttonText: root.res.equivalence && root.res.equivalence.includedApp
                    ? (root.res.equivalence.nameIncluded ? (qsTr("Open") + " " + root.res.equivalence.nameIncluded).toUpperCase() : qsTr("Open").toUpperCase())
                    : ""
                buttonIcon: "play"
                onActivated: if (root.res.equivalence && root.res.equivalence.includedApp) root.app.launchNakarApp(root.res.equivalence.includedApp)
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
        visible: !root.app.searchLoading && (root.res.items || []).length === 0 && !root.res.equivalence
        anchors.centerIn: parent
        width: Math.min(460, parent.width - 2 * root.side)
        title: qsTr("No results").toUpperCase()
        line: qsTr("Try another name or switch to All.")
    }

    ScrollBar { target: grid; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
