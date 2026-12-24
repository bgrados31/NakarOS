import QtQuick
import Nakar.Parts
import ".."

// Search results in Tactical: Windows equivalents, typo correction, and ALL / FLATHUB / NIX tabs.
Item {
    id: root
    required property var app
    readonly property var res: app.searchRes || ({ items: [], total: 0, nixTotal: 0 })
    readonly property int cols: width >= 1160 ? 4 : width >= 820 ? 3 : width >= 460 ? 2 : 1
    readonly property real availW: Math.max(100, width - 2 * Theme.rim)

    GridView {
        id: grid
        x: Theme.rim; y: 0
        width: root.availW + Theme.gutter
        height: parent.height
        bottomMargin: 24
        cellWidth: Math.floor((root.availW + Theme.gutter) / root.cols)
        cellHeight: 184 + Theme.gutter
        cacheBuffer: 420
        boundsBehavior: Flickable.StopAtBounds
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
            width: root.availW; spacing: 12; topPadding: Theme.rim; bottomPadding: 16

            Flow {
                width: parent.width; spacing: 12
                Chips {
                    width: Math.min(280, parent.width)
                    options: [
                        { id: "all", label: "TODO" },
                        { id: "flathub", label: "FLATHUB" },
                        { id: "nix", label: (root.res.nixTotal || 0) > 0 ? "NIX (%1)".arg(root.res.nixTotal) : "NIX" }
                    ]
                    current: root.app.searchOrigin
                    onPicked: id => root.app.setSearchOrigin(id)
                }
                TextButton {
                    visible: root.app.searchOrigin !== "nix"
                    height: 32
                    text: root.app.searchVerified ? "VERIFICADAS ✓" : "VERIFICADAS"
                    filled: root.app.searchVerified
                    onClicked: root.app.toggleSearchVerified()
                }
                Text {
                    height: 32; verticalAlignment: Text.AlignVCenter
                    text: root.app.searchLoading ? "BUSCANDO…" : Format.plural(root.res.total || 0, "RESULTADO", "RESULTADOS")
                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1
                }
            }

            Text {
                visible: !!root.res.corrected
                text: "CORREGIDO A «%1»".arg((root.res.corrected || "").toUpperCase())
                color: Theme.gold; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.8
            }

            // Windows equivalent strip
            Rectangle {
                visible: !!root.res.equivalence
                width: parent.width; height: eqFlow.implicitHeight + 24
                color: Theme.fade(Theme.teal, 0.12); border.width: 1; border.color: Theme.teal
                Rectangle { width: 4; height: parent.height; color: Theme.teal }
                Flow {
                    id: eqFlow
                    anchors.fill: parent; anchors.leftMargin: 16; anchors.rightMargin: 12; anchors.topMargin: 12; anchors.bottomMargin: 12; spacing: 12
                    Column {
                        width: root.res.equivalence && root.res.equivalence.includedApp && parent.width >= 460
                            ? Math.max(180, parent.width - eqBtn.width - 12) : parent.width
                        spacing: 4
                        Text {
                            width: parent.width; elide: Text.ElideRight
                            text: root.res.equivalence ? "EQUIVALENTE A %1".arg(root.res.equivalence.title.toUpperCase()) : ""
                            color: Theme.teal; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1
                        }
                        Text {
                            width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.2
                            text: root.res.equivalence ? root.res.equivalence.explanation : ""
                            color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13
                        }
                    }
                    TextButton {
                        id: eqBtn
                        visible: !!root.res.equivalence && !!root.res.equivalence.includedApp
                        filled: true
                        text: root.res.equivalence && root.res.equivalence.nameIncluded
                            ? "ABRIR %1".arg(root.res.equivalence.nameIncluded.toUpperCase()) : "ABRIR"
                        onClicked: if (root.res.equivalence && root.res.equivalence.includedApp) root.app.launchNakarApp(root.res.equivalence.includedApp)
                    }
                }
            }
        }

        delegate: Item {
            required property var modelData
            width: grid.cellWidth; height: grid.cellHeight
            AppTile { width: grid.cellWidth - Theme.gutter; height: 184; app: root.app; item: modelData; onClicked: root.app.openApp(modelData) }
        }
    }

    EmptyPage {
        visible: !root.app.searchLoading && (root.res.items || []).length === 0 && !root.res.equivalence
        anchors.centerIn: parent; width: Math.min(460, parent.width - 2 * Theme.rim)
        title: "SIN RESULTADOS"
        line: "No hay coincidencias para «%1». Prueba otro nombre o cambia a TODO.".arg(root.app.query.trim())
    }

    ScrollBar { target: grid; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
