import QtQuick
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Updates page: left-aligned SectionHead + CreamButtons (Check / Update all), auto-update & source
// control plate, and amber-accented match-history update rows with release notes.
Item {
    id: root
    required property var app
    readonly property var d: app.updatesData || ({ items: [] })
    readonly property var items: d.items || []
    readonly property real side: width < 500 ? 10 : 24
    readonly property bool narrow: width < 640

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: body.implicitHeight + 40
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 5000
        clip: true

        Column {
            id: body
            x: root.side
            y: 0
            width: Math.max(100, flick.width - 2 * root.side)
            spacing: 12

            // Title row + Check / Update all buttons
            Item {
                width: parent.width
                height: root.narrow ? headCol.implicitHeight + 24 : 64
                Column {
                    id: headCol
                    width: parent.width
                    y: root.narrow ? 12 : Math.round((parent.height - height) / 2)
                    spacing: 10
                    Item {
                        width: parent.width
                        height: 44
                        SectionHead {
                            anchors.verticalCenter: parent.verticalCenter
                            width: root.narrow ? parent.width : Math.max(80, parent.width - topBtns.width - 16)
                            title: qsTr("Updates").toUpperCase()
                            extra: root.items.length
                                ? Format.plural(root.items.length, qsTr("app to update").toUpperCase(), qsTr("apps to update").toUpperCase())
                                : qsTr("All up to date").toUpperCase()
                        }
                        Row {
                            id: topBtns
                            visible: !root.narrow
                            anchors.right: parent.right
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 10
                            CreamButton {
                                width: 148; height: 44
                                dark: true
                                icon: "restart"
                                text: qsTr("Check").toUpperCase()
                                enabled: !root.app.updatesLoading
                                onClicked: root.app.loadUpdates(true)
                            }
                            CreamButton {
                                visible: root.items.length > 0
                                width: 204; height: 44
                                icon: "download"
                                text: qsTr("Update all").toUpperCase()
                                onClicked: root.app.updateAll()
                            }
                        }
                    }
                    Row {
                        visible: root.narrow
                        spacing: 8
                        CreamButton {
                            width: Math.min(148, (parent.width - 8) / 2); height: 40
                            dark: true; icon: "restart"; text: qsTr("Check").toUpperCase()
                            enabled: !root.app.updatesLoading
                            onClicked: root.app.loadUpdates(true)
                        }
                        CreamButton {
                            visible: root.items.length > 0
                            width: Math.min(200, (parent.width - 8) / 2); height: 40
                            icon: "download"; text: qsTr("Update all").toUpperCase()
                            onClicked: root.app.updateAll()
                        }
                    }
                }
            }

            // Auto-update + sources + repair strip
            Rectangle {
                width: parent.width
                height: optCol.implicitHeight + 24
                color: Theme.navA(0.55)
                border.width: 1
                border.color: Theme.lineA(0.08)
                Rectangle { width: 4; height: parent.height; color: root.items.length ? ST.amber(Theme) : Theme.teal }
                Column {
                    id: optCol
                    anchors.fill: parent
                    anchors.leftMargin: 20; anchors.rightMargin: 14; anchors.topMargin: 12; anchors.bottomMargin: 12
                    spacing: 10
                    Check {
                        width: parent.width
                        checked: !!root.d.autoUpdate
                        tint: Theme.teal
                        text: qsTr("Update automatically")
                        hint: [
                            root.d.lastCheck > 0 ? FS.dateShort(root.d.lastCheck) : qsTr("Checked once a day"),
                            root.d.measure ? qsTr("Metered connection") : ""
                        ].filter(Boolean).join(" · ")
                        onToggled: root.app.saveSettings(!root.d.autoUpdate, root.d.verifyDaily !== false)
                    }
                    Flow {
                        width: parent.width
                        spacing: 8
                        CreamButton {
                            height: 38
                            dark: true
                            text: "%1 (%2)".arg(qsTr("Download sources").toUpperCase()).arg((root.app.remotes || []).length)
                            onClicked: root.app.openRemotes()
                        }
                        CreamButton {
                            height: 38
                            dark: true
                            text: qsTr("Repair installed apps").toUpperCase()
                            onClicked: root.app.repairFlatpak()
                        }
                    }
                }
            }

            // Pending updates as match-history rows with amber left strip
            Repeater {
                model: root.items
                delegate: Item {
                    id: uRow
                    required property var modelData
                    readonly property var job: root.app.jobFor(modelData.id)
                    readonly property var tier: ST.tierOf(modelData.category || (root.app.installedMap[modelData.id] ? root.app.installedMap[modelData.id].category : ""), Theme)
                    readonly property bool hot: uMa.containsMouse
                    width: parent.width
                    height: Math.max(74, uCol.implicitHeight + 24)

                    Rectangle {
                        anchors.fill: parent
                        gradient: Gradient {
                            orientation: Gradient.Horizontal
                            GradientStop { position: 0; color: Theme.fade(uRow.tier[0], uRow.hot ? 0.95 : 0.75) }
                            GradientStop { position: 1; color: Theme.fade(Theme.panel, uRow.hot ? 0.9 : 0.7) }
                        }
                    }
                    Rectangle { width: 4; height: parent.height; color: ST.amber(Theme) }
                    MouseArea { id: uMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openApp(uRow.modelData) }

                    Column {
                        id: uCol
                        anchors.fill: parent
                        anchors.leftMargin: 18; anchors.rightMargin: 14; anchors.topMargin: 12; anchors.bottomMargin: 12
                        spacing: 8
                        Flow {
                            width: parent.width
                            spacing: 12
                            Row {
                                width: parent.width < 460 ? parent.width : Math.max(140, parent.width - uBtn.width - 12)
                                spacing: 14
                                AppArt {
                                    width: 48; height: 48
                                    anchors.verticalCenter: parent.verticalCenter
                                    app: root.app
                                    sourceUrl: uRow.modelData.icon || ""
                                    fallbackText: uRow.modelData.name || "?"
                                    diamondFallback: true
                                    tint: uRow.tier[2]
                                }
                                Column {
                                    width: Math.max(60, parent.width - 62)
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 2
                                    Text {
                                        width: parent.width; elide: Text.ElideRight
                                        text: uRow.modelData.name || ""
                                        color: Theme.cream
                                        font.family: Theme.ui
                                        font.pixelSize: 16
                                        font.weight: Font.DemiBold
                                    }
                                    Text {
                                        width: parent.width; elide: Text.ElideRight
                                        text: [
                                            uRow.modelData.currentVersion && uRow.modelData.freshVersion
                                                ? "v%1 → v%2".arg(uRow.modelData.currentVersion).arg(uRow.modelData.freshVersion)
                                                : (uRow.modelData.freshVersion ? "v" + uRow.modelData.freshVersion : ""),
                                            uRow.modelData.download > 0 ? FS.human(uRow.modelData.download) : ""
                                        ].filter(Boolean).join("  ·  ")
                                        color: ST.amber(Theme)
                                        font.family: Theme.ui
                                        font.pixelSize: 12
                                        font.weight: Font.Bold
                                        font.letterSpacing: 0.6
                                    }
                                }
                            }
                            CreamButton {
                                id: uBtn
                                width: root.narrow ? 120 : 156
                                height: 40
                                icon: uRow.job ? "" : "download"
                                text: (uRow.job ? qsTr("Queued") : qsTr("Update")).toUpperCase()
                                enabled: !uRow.job
                                onClicked: root.app.updateApp(uRow.modelData)
                            }
                        }
                        Text {
                            visible: !!uRow.modelData.news
                            width: parent.width
                            wrapMode: Text.Wrap
                            textFormat: Text.PlainText
                            text: "%1: %2".arg(qsTr("What's new").toUpperCase()).arg(uRow.modelData.news || "")
                            color: Theme.creamA(0.75)
                            font.family: Theme.ui
                            font.pixelSize: 12
                        }
                    }

                    Rectangle {
                        visible: !!uRow.job
                        anchors.bottom: parent.bottom
                        height: 3
                        width: parent.width * (uRow.job && uRow.job.progress >= 0 ? Math.max(0, Math.min(1, uRow.job.progress / 100)) : 0.35)
                        color: Theme.teal
                    }
                }
            }
        }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
