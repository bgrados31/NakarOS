import QtQuick
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS

// Updates in Tactical: release notes, update all, auto-update on AC+Wi-Fi, and source management.
Item {
    id: root
    required property var app
    readonly property var d: app.updatesData || ({ items: [] })
    readonly property var items: d.items || []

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
            spacing: 16

            // Status header
            Rectangle {
                width: parent.width; height: topF.implicitHeight + 24
                color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.16)
                Rectangle { width: 4; height: parent.height; color: root.items.length ? Theme.gold : Theme.teal }
                Flow {
                    id: topF
                    anchors.fill: parent; anchors.leftMargin: 16; anchors.rightMargin: 12; anchors.topMargin: 12; anchors.bottomMargin: 12; spacing: 12
                    Column {
                        width: parent.width < 520 ? parent.width : Math.max(180, parent.width - topBtns.width - 12); spacing: 4
                        Title {
                            width: parent.width; elide: Text.ElideRight
                            text: root.items.length
                                ? Format.plural(root.items.length, "ACTUALIZACIÓN PENDIENTE", "ACTUALIZACIONES PENDIENTES")
                                : "TODO AL DÍA"
                            color: Theme.white; size: 28
                        }
                        Text {
                            width: parent.width; wrapMode: Text.Wrap
                            text: root.d.lastCheck > 0
                                ? "ÚLTIMA COMPROBACIÓN: %1".arg(FS.dateShort(root.d.lastCheck))
                                : "SE COMPRUEBA UNA VEZ AL DÍA SIN MOLESTAR"
                            color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                        }
                    }
                    Flow {
                        id: topBtns
                        width: parent.width < 520 ? parent.width : check.width + (every.visible ? every.width + 8 : 0)
                        spacing: 8
                        TextButton { id: check; text: "COMPROBAR"; enabled: !root.app.updatesLoading; onClicked: root.app.loadUpdates(true) }
                        TextButton { id: every; visible: root.items.length > 0; text: "ACTUALIZAR TODO"; filled: true; onClicked: root.app.updateAll() }
                    }
                }
            }

            // Options: auto-update (uses Check from Nakar.Parts) + sources + repair
            Rectangle {
                width: parent.width; height: optCol.implicitHeight + 24
                color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.12)
                Column {
                    id: optCol; anchors.fill: parent; anchors.margins: 12; spacing: 12
                    Check {
                        width: parent.width
                        checked: !!root.d.autoUpdate
                        tint: Theme.teal
                        text: "Actualizar solos al estar enchufado y con Wi-Fi"
                        hint: "%1 · %2".arg(root.d.plugged ? "Enchufado" : "Con batería").arg(root.d.measure ? "Datos móviles (en pausa)" : "Conexión sin límite")
                        onToggled: root.app.saveSettings(!root.d.autoUpdate, root.d.verifyDaily !== false)
                    }
                    Flow {
                        width: parent.width; spacing: 8
                        TextButton { text: "ORÍGENES (%1)".arg((root.app.remotes || []).length); onClicked: root.app.openRemotes() }
                        TextButton { text: "REPARAR LO INSTALADO"; onClicked: root.app.repairFlatpak() }
                    }
                }
            }

            // Update rows with release notes
            Repeater {
                model: root.items
                Rectangle {
                    id: uRow
                    required property var modelData
                    readonly property var job: root.app.jobFor(modelData.id)
                    width: parent.width; height: uCol.implicitHeight + 24
                    color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.14)
                    Column {
                        id: uCol; anchors.fill: parent; anchors.margins: 12; spacing: 8
                        Flow {
                            width: parent.width; spacing: 12
                            Row {
                                width: parent.width < 440 ? parent.width : Math.max(140, parent.width - uBtn.width - 12)
                                spacing: 12
                                AppArt { width: 40; height: 40; anchors.verticalCenter: parent.verticalCenter; app: root.app; sourceUrl: uRow.modelData.icon || ""; fallbackText: uRow.modelData.name; diamondFallback: true }
                                Column {
                                    width: Math.max(60, parent.width - 52); anchors.verticalCenter: parent.verticalCenter; spacing: 2
                                    Text { width: parent.width; elide: Text.ElideRight; text: uRow.modelData.name.toUpperCase(); color: Theme.white; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold }
                                    Text {
                                        width: parent.width; elide: Text.ElideRight
                                        text: [
                                            uRow.modelData.currentVersion && uRow.modelData.freshVersion ? "%1 → %2".arg(uRow.modelData.currentVersion).arg(uRow.modelData.freshVersion) : (uRow.modelData.freshVersion || ""),
                                            uRow.modelData.download > 0 ? FS.human(uRow.modelData.download) : ""
                                        ].filter(Boolean).join("  ·  ")
                                        color: Theme.gold; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
                                    }
                                }
                            }
                            TextButton {
                                id: uBtn
                                text: uRow.job ? "EN COLA" : "ACTUALIZAR"; filled: !uRow.job; enabled: !uRow.job
                                onClicked: root.app.updateApp(uRow.modelData)
                            }
                        }
                        Text {
                            visible: !!uRow.modelData.news
                            width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
                            text: "NOVEDADES: %1".arg(uRow.modelData.news || "")
                            color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 12
                        }
                    }
                }
            }
        }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
