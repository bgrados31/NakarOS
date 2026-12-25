import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Installed apps in match-history row style: tier gradient strip, 4px accent bar (amber when update waits),
// icon, mixed-case name and summary, version/size column, and double-framed CreamButtons.
Item {
    id: root
    required property var app
    readonly property var d: app.installedData || ({ items: [], totalBytes: 0, counters: {} })
    readonly property var counts: d.counters || ({})
    readonly property real side: width < 500 ? 10 : 24
    readonly property bool narrow: width < 640
    readonly property bool tiny: width < 400

    ListView {
        id: list
        anchors.fill: parent
        anchors.leftMargin: root.side
        anchors.rightMargin: root.side
        topMargin: 0
        bottomMargin: 30
        spacing: 6
        cacheBuffer: 420
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 5000
        clip: true
        model: root.d.items || []

        property real prevOriginY: 0
        onOriginYChanged: {
            if (Math.abs(contentY - prevOriginY) < 4 || contentY < originY) contentY = originY;
            prevOriginY = originY;
        }
        Component.onCompleted: { prevOriginY = originY; contentY = originY; }

        header: Column {
            width: list.width
            spacing: 8
            bottomPadding: 12

            // Title row + Install from file button
            Item {
                width: parent.width
                height: 64
                SectionHead {
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(80, parent.width - fileBtn.width - 16)
                    title: qsTr("Library").toUpperCase()
                    extra: [
                        (root.counts.all || 0) > 0 ? Format.plural(root.counts.all, qsTr("app").toUpperCase(), qsTr("apps").toUpperCase()) : "",
                        !root.tiny && root.d.totalBytes > 0 ? FS.human(root.d.totalBytes).toUpperCase() : ""
                    ].filter(Boolean).join(" · ")
                }
                CreamButton {
                    id: fileBtn
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    width: root.width < 620 ? 44 : 248
                    height: 44
                    dark: true
                    icon: "download"
                    text: root.width < 620 ? "" : qsTr("Install a file…").toUpperCase()
                    onClicked: root.app.chooseFile()
                }
            }

            // Source filter tabs on hairline
            SectionTabs {
                visible: root.width >= 400
                width: parent.width
                readonly property bool showNums: root.width >= 760
                tabs: Menus.libraryFilters.map(f => {
                    const n = f.id === "all" ? (root.counts.all || 0)
                        : f.id === "flathub" ? (root.counts.flathub || 0)
                        : f.id === "nix" ? (root.counts.nix || 0)
                        : f.id === "file" ? (root.counts.file || 0)
                        : f.id === "system" ? (root.counts.system || 0)
                        : (root.counts.unused || 0);
                    return { key: f.id, name: f.label.toUpperCase() + (showNums && n > 0 ? "  " + n : "") };
                })
                current: root.app.libFilter
                onPick: k => root.app.setLibFilter(k)
            }

            // Sort selector
            Flow {
                width: parent.width
                spacing: 6
                Repeater {
                    model: Menus.libraryOrder
                    delegate: Rectangle {
                        id: oBtn
                        required property var modelData
                        readonly property bool on: root.app.libSort === modelData.id
                        width: oLbl.implicitWidth + 18
                        height: 28
                        color: on ? Theme.creamA(0.14) : oMa.containsMouse ? Theme.creamA(0.08) : "transparent"
                        border.width: 1
                        border.color: on ? Theme.teal : Theme.lineA(0.16)
                        Text {
                            id: oLbl; anchors.centerIn: parent
                            text: oBtn.modelData.label.toUpperCase()
                            color: oBtn.on ? Theme.white : Theme.creamA(0.65)
                            font.family: Theme.ui
                            font.pixelSize: 11
                            font.weight: Font.Bold
                            font.letterSpacing: 0.8
                        }
                        MouseArea { id: oMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.setLibSort(oBtn.modelData.id) }
                    }
                }
            }
        }

        delegate: Item {
            id: row
            required property var modelData
            readonly property var appItem: modelData
            readonly property var tier: ST.tierOf(appItem.category || "", Theme)
            readonly property var upd: root.app.updatesMap[appItem.id] || null
            readonly property var job: root.app.jobFor(appItem.id)
            readonly property bool hot: rm.containsMouse
            width: list.width
            height: root.tiny ? 60 : 74

            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: Theme.fade(row.tier[0], row.hot ? 0.95 : 0.75) }
                    GradientStop { position: 1; color: Theme.fade(Theme.panel, row.hot ? 0.9 : 0.7) }
                }
            }
            Rectangle { width: 4; height: parent.height; color: row.upd ? ST.amber(Theme) : row.tier[2] }
            MouseArea { id: rm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openApp(row.appItem) }

            AppArt {
                id: rIcon
                visible: btnRow.x > x + width + 8
                x: 18
                anchors.verticalCenter: parent.verticalCenter
                width: root.tiny ? 36 : 48
                height: width
                app: root.app
                sourceUrl: row.appItem.icon || ""
                fallbackText: row.appItem.name || "?"
                diamondFallback: true
                tint: row.tier[2]
            }

            Column {
                x: rIcon.visible ? rIcon.x + rIcon.width + 16 : 16
                anchors.verticalCenter: parent.verticalCenter
                width: Math.max(60, (facts.visible ? facts.x : btnRow.x) - x - 16)
                spacing: 2
                Text {
                    width: parent.width
                    elide: Text.ElideRight
                    text: row.appItem.name || ""
                    color: Theme.cream
                    font.family: Theme.ui
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                }
                Text {
                    visible: !root.tiny && text !== ""
                    width: parent.width
                    elide: Text.ElideRight
                    text: row.job ? (FS.opVerb(row.job.op) + (row.job.progress >= 0 ? " · %1 %".arg(Math.round(row.job.progress)) : "…")).toUpperCase()
                        : row.upd ? (qsTr("Update available") + (row.upd.freshVersion ? " · v" + row.upd.freshVersion : "")).toUpperCase()
                        : (row.appItem.summary || FS.textUsage(row.appItem) || "")
                    color: row.job ? Theme.teal : row.upd ? ST.amber(Theme) : Theme.creamA(0.6)
                    font.family: Theme.ui
                    font.pixelSize: 12
                    font.weight: row.job || row.upd ? Font.Bold : Font.Medium
                    font.letterSpacing: row.job || row.upd ? 0.8 : 0
                }
            }

            // Version and size · origin column (right-aligned)
            Column {
                id: facts
                visible: !root.narrow
                x: btnRow.x - width - 24
                anchors.verticalCenter: parent.verticalCenter
                width: 160
                spacing: 2
                Text {
                    anchors.right: parent.right
                    width: Math.min(implicitWidth, parent.width)
                    elide: Text.ElideRight
                    text: row.appItem.version ? "v" + row.appItem.version : ""
                    color: Theme.cream
                    font.family: Theme.ui
                    font.pixelSize: 13
                    font.weight: Font.DemiBold
                }
                Text {
                    anchors.right: parent.right
                    width: Math.min(implicitWidth, parent.width)
                    elide: Text.ElideRight
                    text: [
                        row.appItem.size > 0 ? FS.human(row.appItem.size) : "",
                        (row.appItem.systemLabel || FS.originLabel(row.appItem.origin)).toUpperCase()
                    ].filter(Boolean).join(" · ")
                    color: Theme.creamA(0.55)
                    font.family: Theme.ui
                    font.pixelSize: 11
                    font.weight: Font.Medium
                    font.letterSpacing: 0.4
                }
            }

            // Action CreamButtons in fixed columns
            Row {
                id: btnRow
                anchors.right: parent.right
                anchors.rightMargin: 12
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8
                CreamButton {
                    visible: !!row.upd && !row.job
                    width: root.narrow ? 40 : 148
                    height: 40
                    dark: true
                    icon: "download"
                    text: root.narrow ? "" : qsTr("Update").toUpperCase()
                    enabled: !row.job
                    onClicked: root.app.updateApp(row.appItem)
                }
                CreamButton {
                    width: root.narrow ? 40 : 104
                    height: 40
                    icon: root.narrow ? "play" : ""
                    text: root.narrow ? "" : (row.job ? qsTr("Working") : qsTr("Open")).toUpperCase()
                    enabled: !row.job
                    onClicked: root.app.launchApp(row.appItem)
                }
                CreamButton {
                    visible: !!row.appItem.guarded
                    width: 40
                    height: 40
                    dark: true
                    icon: "lock"
                    enabled: false
                }
                CreamButton {
                    visible: !row.appItem.guarded
                    width: 40
                    height: 40
                    dark: true
                    icon: "trash"
                    enabled: !row.job
                    onClicked: root.app.uninstallApp(row.appItem, false)
                }
            }

            Rectangle {
                visible: !!row.job
                anchors.bottom: parent.bottom
                height: 3
                width: parent.width * (row.job && row.job.progress >= 0 ? Math.max(0, Math.min(1, row.job.progress / 100)) : 0.35)
                color: Theme.teal
                Behavior on width { NumberAnimation { duration: 200 } }
            }
        }
    }

    EmptyPage {
        visible: !root.app.libLoading && (root.d.items || []).length === 0
        anchors.centerIn: parent
        width: Math.min(440, parent.width - 2 * root.side)
        title: (root.app.libFilter === "unused" ? qsTr("All up to date") : qsTr("No results")).toUpperCase()
        line: root.app.libFilter === "unused"
            ? qsTr("You have used all your apps in the last month.")
            : qsTr("Apps you install will appear here.")
    }

    ScrollBar { target: list; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
