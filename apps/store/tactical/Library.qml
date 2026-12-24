import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// My apps in Tactical: fixed buttons that never shift, dimmed lock on apps bundled with NakarOS.
Item {
    id: root
    required property var app
    readonly property var d: app.installedData || ({ items: [], totalBytes: 0, counters: {} })
    readonly property var counts: d.counters || ({})

    ListView {
        id: list
        anchors.fill: parent
        anchors.leftMargin: Theme.rim; anchors.rightMargin: Theme.rim
        topMargin: Theme.rim; bottomMargin: 24
        spacing: 8
        cacheBuffer: 420
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        model: root.d.items || []

        property real prevOriginY: 0
        onOriginYChanged: {
            if (Math.abs(contentY - prevOriginY) < 4 || contentY < originY) contentY = originY;
            prevOriginY = originY;
        }
        Component.onCompleted: { prevOriginY = originY; contentY = originY; }

        header: Column {
            width: list.width; spacing: 12; bottomPadding: 16
            Flow {
                width: parent.width; spacing: 12
                Column {
                    width: parent.width < 460 ? parent.width : Math.max(180, parent.width - fileBtn.width - 12); spacing: 4
                    Title { text: "MIS PROGRAMAS"; color: Theme.white; size: 28 }
                    Text {
                        width: parent.width; elide: Text.ElideRight
                        text: [
                            Format.plural(root.counts.all || 0, "INSTALADO", "INSTALADOS"),
                            root.d.totalBytes > 0 ? FS.human(root.d.totalBytes).toUpperCase() : ""
                        ].filter(Boolean).join("  ·  ")
                        color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.8
                    }
                }
                TextButton { id: fileBtn; text: "INSTALAR DESDE ARCHIVO…"; filled: true; onClicked: root.app.chooseFile() }
            }

            Flow {
                width: parent.width; spacing: 8
                Repeater {
                    model: Menus.libraryFilters
                    Rectangle {
                        id: fBtn
                        required property var modelData
                        readonly property bool on: root.app.libFilter === modelData.id
                        readonly property int n: modelData.id === "all" ? (root.counts.all || 0)
                            : modelData.id === "flathub" ? (root.counts.flathub || 0)
                            : modelData.id === "nix" ? (root.counts.nix || 0)
                            : modelData.id === "file" ? (root.counts.file || 0)
                            : modelData.id === "system" ? (root.counts.system || 0)
                            : (root.counts.unused || 0)
                        width: fTxt.implicitWidth + 20; height: 28
                        color: on ? Theme.cream : Theme.creamA(fm.containsMouse ? 0.14 : 0.06)
                        border.width: on ? 0 : 1; border.color: Theme.lineA(0.2)
                        Text {
                            id: fTxt; anchors.centerIn: parent
                            text: fBtn.n > 0 ? "%1 (%2)".arg(fBtn.modelData.label.toUpperCase()).arg(fBtn.n) : fBtn.modelData.label.toUpperCase()
                            color: fBtn.on ? Theme.nav : Theme.cream
                            font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.6
                        }
                        MouseArea { id: fm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.setLibFilter(fBtn.modelData.id) }
                    }
                }
            }

            Chips {
                width: Math.min(380, parent.width)
                options: Menus.libraryOrder.map(o => ({ id: o.id, label: o.label.toUpperCase() }))
                current: root.app.libSort
                onPicked: id => root.app.setLibSort(id)
            }
        }

        delegate: Rectangle {
            id: row
            required property var modelData
            readonly property var upd: root.app.updatesMap[modelData.id] || null
            readonly property var job: root.app.jobFor(modelData.id)
            readonly property bool stack: width < 520
            width: list.width
            height: stack ? 112 : 68
            color: rm.containsMouse ? Theme.mix(Theme.panel, Theme.teal, 0.08) : Theme.panel
            border.width: 1; border.color: rm.containsMouse ? Theme.teal : Theme.lineA(0.12)
            MouseArea { id: rm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openApp(row.modelData) }

            AppArt {
                id: rIcon
                x: 12; y: row.stack ? 12 : Math.round((parent.height - height) / 2)
                width: 40; height: 40
                app: root.app; sourceUrl: row.modelData.icon || ""; fallbackText: row.modelData.name
                diamondFallback: true; tint: FS.tierAccent(row.modelData.category || "", Theme)
            }

            Column {
                id: rInfo
                x: 64
                y: row.stack ? 12 : Math.round((parent.height - height) / 2)
                width: Math.max(80, row.stack ? parent.width - 76 : btnRow.x - 76)
                spacing: 2
                Row {
                    width: parent.width; spacing: 8
                    Text {
                        width: Math.min(implicitWidth, Math.max(40, parent.width - tagTxt.implicitWidth - 8))
                        elide: Text.ElideRight
                        text: row.modelData.name.toUpperCase()
                        color: Theme.white; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 0.6
                    }
                    Text {
                        id: tagTxt
                        anchors.verticalCenter: parent.verticalCenter
                        text: (row.modelData.systemLabel || FS.originLabel(row.modelData.origin)).toUpperCase()
                        color: row.modelData.origin === "system" ? Theme.teal : row.modelData.origin === "nix" ? Theme.violet : Theme.muted
                        font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 0.8
                    }
                }
                Text {
                    width: parent.width; elide: Text.ElideRight
                    text: [
                        row.modelData.version ? "v%1".arg(row.modelData.version) : "",
                        row.modelData.size > 0 ? FS.human(row.modelData.size) : "",
                        FS.textUsage(row.modelData)
                    ].filter(Boolean).join("  ·  ") || row.modelData.summary || ""
                    color: Theme.creamA(0.68); font.family: Theme.ui; font.pixelSize: 12
                }
            }

            // Fixed positions (dimmed lock right where the trash icon goes)
            Row {
                id: btnRow
                anchors.right: parent.right; anchors.rightMargin: 12
                y: row.stack ? parent.height - height - 12 : Math.round((parent.height - height) / 2)
                spacing: 8
                TextButton {
                    visible: !!row.upd && !row.job
                    text: "ACTUALIZAR"; filled: true
                    onClicked: root.app.updateApp(row.modelData)
                }
                TextButton {
                    text: row.job ? "EN CURSO" : "ABRIR"
                    enabled: !row.job
                    onClicked: root.app.launchApp(row.modelData)
                }
                Item {
                    width: 34; height: 34
                    Rectangle {
                        anchors.fill: parent
                        color: !row.modelData.guarded && ofMa.containsMouse ? Theme.fade(Theme.danger, 0.2) : Theme.creamA(0.05)
                        border.width: 1; border.color: !row.modelData.guarded && ofMa.containsMouse ? Theme.danger : Theme.lineA(0.16)
                    }
                    VIcon {
                        anchors.centerIn: parent; size: 15
                        name: row.modelData.guarded ? "lock" : "trash"
                        color: row.modelData.guarded ? Theme.muted : ofMa.containsMouse ? Theme.danger : Theme.creamA(0.8)
                        opacity: row.modelData.guarded ? 0.45 : 1
                    }
                    MouseArea {
                        id: ofMa; anchors.fill: parent; hoverEnabled: true
                        enabled: !row.modelData.guarded && !row.job
                        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: root.app.uninstallApp(row.modelData, false)
                    }
                }
            }

            Bar {
                visible: !!row.job
                anchors.bottom: parent.bottom; width: parent.width; height: 4; tint: Theme.teal
                value: row.job && row.job.progress >= 0 ? row.job.progress / 100 : 0.35
            }
        }
    }

    EmptyPage {
        visible: !root.app.libLoading && (root.d.items || []).length === 0
        anchors.centerIn: parent; width: Math.min(440, parent.width - 2 * Theme.rim)
        title: root.app.libFilter === "unused" ? "TODO EN USO" : "SIN PROGRAMAS AQUÍ"
        line: root.app.libFilter === "unused" ? "Ningún programa lleva más de 30 días sin abrirse." : "Instala programas desde el catálogo o desde un archivo."
    }

    ScrollBar { target: list; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
