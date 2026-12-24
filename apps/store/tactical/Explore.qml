import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// Browse categories in Tactical with a pixel-aligned virtualized grid of AppTile.
Item {
    id: root
    required property var app
    readonly property int cols: width >= 1160 ? 4 : width >= 820 ? 3 : width >= 460 ? 2 : 1
    readonly property real availW: Math.max(100, width - 2 * Theme.rim)
    readonly property real cw: Math.floor((availW - (cols - 1) * Theme.gutter) / cols)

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
            width: root.availW; spacing: 12; topPadding: Theme.rim; bottomPadding: 16

            Flickable {
                width: parent.width; height: 32
                contentWidth: cRow.implicitWidth; flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds; clip: true
                Row {
                    id: cRow; spacing: 8
                    Repeater {
                        model: Menus.categories
                        Rectangle {
                            id: cChip
                            required property var modelData
                            readonly property bool on: root.app.catKey === modelData.key
                            width: cLbl.implicitWidth + 20; height: 32
                            color: on ? Theme.cream : Theme.creamA(cm.containsMouse ? 0.14 : 0.06)
                            border.width: on ? 0 : 1; border.color: Theme.lineA(0.2)
                            Text {
                                id: cLbl; anchors.centerIn: parent
                                text: cChip.modelData.name.toUpperCase()
                                color: cChip.on ? Theme.nav : Theme.cream
                                font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                            }
                            MouseArea { id: cm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.pickCategory(cChip.modelData.key) }
                        }
                    }
                }
            }

            Flow {
                width: parent.width; spacing: 12
                Chips {
                    width: Math.min(264, parent.width)
                    options: [{ id: "flathub", label: "FLATHUB" }, { id: "nix", label: "NIX" }, { id: "all", label: "TODO" }]
                    current: root.app.catOrigin
                    onPicked: id => root.app.setCatOrigin(id)
                }
                Chips {
                    width: Math.min(300, parent.width)
                    options: [{ id: "popular", label: "RELEVANCIA" }, { id: "recent", label: "NOVEDADES" }, { id: "name", label: "A–Z" }]
                    current: root.app.catSort
                    onPicked: id => root.app.setCatSort(id)
                }
                TextButton {
                    visible: root.app.catOrigin !== "nix"
                    height: 32
                    text: root.app.catVerified ? "VERIFICADAS ✓" : "SOLO VERIFICADAS"
                    filled: root.app.catVerified
                    onClicked: root.app.toggleCatVerified()
                }
                Text {
                    height: 32; verticalAlignment: Text.AlignVCenter
                    text: Format.plural(root.app.catTotal, "PROGRAMA", "PROGRAMAS")
                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.8
                }
            }

            Rectangle {
                visible: root.app.catOrigin === "nix"
                width: parent.width; height: nixT.implicitHeight + 16
                color: Theme.fade(Theme.violet, 0.12); border.width: 1; border.color: Theme.violet
                Text {
                    id: nixT; anchors.fill: parent; anchors.margins: 8; wrapMode: Text.Wrap
                    text: "NIX (TU PERFIL DE USUARIO): se instala sin administrador y sin aislamiento de permisos. Los paquetes no libres o inseguros piden confirmación aparte."
                    color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12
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
        visible: !root.app.catLoading && root.app.ready && root.app.catItems.length === 0
        anchors.centerIn: parent; width: Math.min(440, parent.width - 2 * Theme.rim)
        title: "SIN PROGRAMAS"
        line: "Prueba con otra categoría o cambia el origen."
    }

    ScrollBar { target: grid; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
