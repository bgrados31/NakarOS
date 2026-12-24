import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// Full card in Tactical: diamond emblem, cream button (MainButton), permissions with diamond Check,
// screenshots with zoomed viewer, release notes, technical card (DataRow), and similar apps.
Item {
    id: root
    required property var app
    readonly property var d: app.detail || app.detailCard || ({ id: "", name: "" })
    readonly property bool full: !!app.detail
    readonly property var inst: d.installed || app.installedMap[d.id] || null
    readonly property var upd: d.update || app.updatesMap[d.id] || null
    readonly property var act: app.actionState(d)
    readonly property var perms: d.permissions || null
    readonly property var shots: d.captures || []
    readonly property var menuList: Menus.appDetailMenu(app, d, inst)
    readonly property color accent: FS.tierAccent(d.category || "", Theme)
    readonly property bool wide: width >= 860
    readonly property bool low: height < 420
    readonly property int simCols: width >= 1060 ? 3 : width >= 520 ? 2 : 1

    property int shotIdx: 0
    property string lastAppId: ""
    onDChanged: { if ((d.id || "") !== lastAppId) { shotIdx = 0; flick.contentY = 0; lastAppId = d.id || ""; } }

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

            // ── Header with diamond emblem ──
            Item {
                width: parent.width
                height: Math.max(root.low ? 64 : root.width < 520 ? 84 : 108, hText.implicitHeight + 8)
                Item {
                    id: emblem
                    visible: root.width >= 420
                    width: parent.height; height: parent.height; anchors.verticalCenter: parent.verticalCenter
                    Rectangle {
                        anchors.centerIn: parent; width: Math.round(parent.width * 0.68); height: width; rotation: 45
                        color: Theme.navA(0.5); border.width: 2; border.color: root.accent
                    }
                    AppArt {
                        anchors.centerIn: parent; width: Math.round(parent.width * 0.54); height: width
                        app: root.app; sourceUrl: root.d.icon || ""; fallbackText: root.d.name || "?"
                        tint: root.accent; diamondFallback: false
                    }
                }
                Column {
                    id: hText
                    x: emblem.visible ? emblem.width + 16 : 0; anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x; spacing: 4
                    Flow {
                        width: parent.width; spacing: 8
                        Rectangle {
                            visible: !!root.d.nameCategory
                            width: cChip.implicitWidth + 16; height: 20; color: Theme.gold
                            Text { id: cChip; anchors.centerIn: parent; text: (root.d.nameCategory || "").toUpperCase(); color: Theme.nav; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.6 }
                        }
                        Text {
                            height: 20; verticalAlignment: Text.AlignVCenter
                            text: FS.originLabel(root.d.origin).toUpperCase()
                            color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.4
                        }
                        Row {
                            visible: !!root.d.verified
                            height: 20; spacing: 4
                            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 12; color: Theme.teal }
                            Text { anchors.verticalCenter: parent.verticalCenter; text: "VERIFICADA"; color: Theme.teal; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1 }
                        }
                        Text {
                            visible: !!root.d.age
                            height: 20; verticalAlignment: Text.AlignVCenter
                            text: root.d.age ? root.d.age.label.toUpperCase() : ""
                            color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.8
                        }
                    }
                    Title {
                        width: parent.width; elide: Text.ElideRight
                        wrapMode: Text.WordWrap; maximumLineCount: root.low ? 1 : 2
                        text: (root.d.name || "").toUpperCase(); color: Theme.white
                        size: root.low ? 28 : root.width < 520 ? 36 : 52
                    }
                    Text {
                        width: parent.width; elide: Text.ElideRight
                        text: [root.d.developer, root.d.summary].filter(Boolean).join("  ·  ")
                        color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium
                    }
                }
            }

            // Avisos Nix / seguridad / EOL
            Rectangle {
                visible: !!root.d.originNote || !!root.d.insecure || !!root.d.notFree || !!root.d.runtimeEol
                width: parent.width; height: warnT.implicitHeight + 24
                color: root.d.insecure ? Theme.fade(Theme.danger, 0.16) : root.d.notFree || root.d.runtimeEol ? Theme.fade(Theme.gold, 0.14) : Theme.fade(Theme.violet, 0.14)
                border.width: 1; border.color: root.d.insecure ? Theme.danger : root.d.notFree || root.d.runtimeEol ? Theme.gold : Theme.violet
                Text {
                    id: warnT; anchors.fill: parent; anchors.margins: 12; wrapMode: Text.Wrap; lineHeight: 1.25
                    color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
                    text: [
                        root.d.originNote,
                        root.d.notFree ? "LICENCIA NO LIBRE: pedirá confirmación antes de instalarse." : "",
                        root.d.insecure ? "AVISO DE SEGURIDAD: %1".arg(root.d.insecureNotice || "Paquete marcado como inseguro.") : "",
                        root.d.runtimeEol ? "BASE ANTIGUA: el entorno de ejecución de esta app ya no recibe actualizaciones de seguridad." : ""
                    ].filter(Boolean).join("\n")
                }
            }

            // ── Two columns (one when narrow: actions/data first, then screenshots/text) ──
            Item {
                width: parent.width
                readonly property real colR: root.wide ? Math.min(340, Math.round(width * 0.32)) : width
                readonly property real colL: root.wide ? width - colR - 24 : width
                height: root.wide ? Math.max(leftCol.implicitHeight, rightCol.implicitHeight) : rightCol.implicitHeight + leftCol.implicitHeight + 24

                // Right column: actions + technical card
                Column {
                    id: rightCol
                    x: root.wide ? parent.colL + 24 : 0
                    y: 0
                    width: parent.colR
                    spacing: 12

                    MainButton {
                        width: parent.width; height: 56
                        ringed: false
                        icon: root.act.icon || "download"
                        text: (root.act.label || "INSTALAR").toUpperCase()
                        label: root.act.kind === "install" && root.d.download > 0 ? "DESCARGA DE %1".arg(FS.human(root.d.download)) : ""
                        enabled: !!root.act.can
                        onClicked: root.app.primaryAction(root.d)
                    }
                    Bar {
                        visible: root.act.kind === "busy"
                        width: parent.width; height: 4; tint: Theme.teal
                        value: root.act.progress >= 0 ? root.act.progress : 0.35
                    }
                    TextButton {
                        visible: root.act.kind === "busy" && !!root.act.job
                        width: parent.width; text: "CANCELAR OPERACIÓN"
                        onClicked: if (root.act.job) root.app.cancelJob(root.act.job.jobId)
                    }
                    Row {
                        visible: (root.act.kind === "update" || root.menuList.length > 0) && root.act.kind !== "busy"
                        width: parent.width; spacing: 8
                        TextButton {
                            visible: root.act.kind === "update"
                            width: moreBtn.visible ? Math.floor((parent.width - 8) / 2) : parent.width
                            text: "ABRIR"
                            onClicked: root.app.launchApp(root.d)
                        }
                        TextButton {
                            id: moreBtn
                            visible: root.menuList.length > 0
                            width: root.act.kind === "update" ? parent.width - Math.floor((parent.width - 8) / 2) - 8 : parent.width
                            text: "MÁS OPCIONES ▾"
                            onClicked: root.app.menu.openFrom(moreBtn, root.menuList, true)
                        }
                    }

                    // Technical details (uses DataRow with `name` and `value`)
                    Column {
                        width: parent.width; spacing: 2
                        Repeater {
                            model: {
                                const x = root.d, u = root.inst, rows = [];
                                if (!root.full) return rows;
                                rows.push(["ORIGEN", FS.originLabel(x.origin)]);
                                if (x.version || (u && u.version)) rows.push(["VERSIÓN", (u && u.version) || x.version]);
                                if (u && u.version && x.version && u.version !== x.version) rows.push(["NUEVA", x.version]);
                                if (!u && x.download > 0) rows.push(["DESCARGA", FS.human(x.download)]);
                                if (u && u.size > 0) rows.push(["OCUPA", FS.human(u.size)]);
                                else if (x.installedBytes > 0) rows.push(["OCUPARÁ", FS.human(x.installedBytes)]);
                                if (x.age) rows.push(["EDAD", x.age.label]);
                                if (x.license) rows.push(["LICENCIA", FS.shortLicense(x.license)]);
                                if (x.popularity > 0) rows.push(["ESTE MES", "%1 veces".arg(FS.shortNum(x.popularity))]);
                                if (x.developer) rows.push(["DESARROLLA", x.developer]);
                                if (u && FS.textUsage(u)) rows.push(["USO", FS.textUsage(u)]);
                                return rows;
                            }
                            DataRow { required property var modelData; width: parent.width; name: modelData[0]; value: modelData[1] }
                        }
                    }
                }

                // Left column: screenshots, description, release notes, and permissions
                Column {
                    id: leftCol
                    x: 0; y: root.wide ? 0 : rightCol.implicitHeight + 24
                    width: parent.colL
                    spacing: 16

                    // Capturas + visor
                    Column {
                        id: shotsCol
                        visible: root.shots.length > 0
                        width: parent.width; spacing: 8
                        Rectangle {
                            width: parent.width; height: Math.min(400, Math.round(width * 9 / 16))
                            color: Theme.nav; border.width: 1; border.color: Theme.lineA(0.18)
                            AppArt {
                                anchors.fill: parent; anchors.margins: 2
                                app: root.app
                                sourceUrl: root.shots.length ? (root.shots[Math.min(root.shotIdx, root.shots.length - 1)].full || "") : ""
                                decodeWidth: 1100; fillMode: Image.PreserveAspectFit; fallbackIcon: "image"
                            }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.app.openLightbox(root.shots, root.shotIdx) }
                            Repeater {
                                model: root.shots.length > 1 ? [-1, 1] : []
                                Item {
                                    id: arr
                                    required property int modelData
                                    x: modelData < 0 ? 12 : parent.width - 44; anchors.verticalCenter: parent.verticalCenter
                                    width: 32; height: 32
                                    Rectangle { anchors.centerIn: parent; width: 22; height: 22; rotation: 45; color: Theme.navA(0.75); border.width: 1.5; border.color: aMa.containsMouse ? Theme.teal : Theme.creamA(0.7) }
                                    VIcon { anchors.centerIn: parent; name: arr.modelData < 0 ? "prev" : "next"; size: 10; color: Theme.cream }
                                    MouseArea { id: aMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.shotIdx = (root.shotIdx + arr.modelData + root.shots.length) % root.shots.length }
                                }
                            }
                        }
                        Flickable {
                            visible: root.shots.length > 1 && root.width >= 420
                            width: parent.width; height: 60
                            contentWidth: thumbRow.implicitWidth; flickableDirection: Flickable.HorizontalFlick
                            boundsBehavior: Flickable.StopAtBounds; clip: true
                            Row {
                                id: thumbRow; spacing: 8
                                Repeater {
                                    model: root.shots.slice(0, 6)
                                    Rectangle {
                                        id: tBox
                                        required property var modelData
                                        required property int index
                                        width: 104; height: 60; color: Theme.nav
                                        border.width: index === root.shotIdx ? 2 : 1; border.color: index === root.shotIdx ? Theme.teal : Theme.lineA(0.18)
                                        AppArt { anchors.fill: parent; anchors.margins: 2; app: root.app; sourceUrl: tBox.modelData.thumb || tBox.modelData.full || ""; decodeWidth: 220; fillMode: Image.PreserveAspectCrop }
                                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.shotIdx = tBox.index }
                                    }
                                }
                            }
                        }
                    }

                    // Description
                    SectionTitle { width: parent.width; text: "DESCRIPCIÓN" }
                    Text {
                        width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.3; textFormat: Text.PlainText
                        text: root.full ? (root.d.description || root.d.summary || "Sin descripción disponible.") : "CARGANDO…"
                        color: Theme.creamA(0.9); font.family: Theme.ui; font.pixelSize: 14
                    }

                    // Novedades
                    Column {
                        readonly property var vers: root.d.versions || []
                        visible: vers.length > 0
                        width: parent.width; spacing: 8
                        SectionTitle { width: parent.width; text: "NOVEDADES" }
                        Repeater {
                            model: parent.vers.slice(0, 4)
                            Column {
                                required property var modelData
                                width: parent.width; spacing: 2
                                Text {
                                    text: modelData.date > 0 ? "v%1  ·  %2".arg(modelData.version).arg(FS.dateShort(modelData.date)) : "v%1".arg(modelData.version)
                                    color: Theme.gold; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.6
                                }
                                Text {
                                    visible: !!modelData.notes
                                    width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
                                    text: modelData.notes || ""; color: Theme.creamA(0.8); font.family: Theme.ui; font.pixelSize: 13
                                }
                            }
                        }
                    }

                    // Permissions and trust (uses diamond Check from Nakar.Parts)
                    Column {
                        visible: !!root.perms && root.perms.available
                        width: parent.width; spacing: 12
                        SectionTitle {
                            width: parent.width; text: "PERMISOS Y CONFIANZA"
                            note: root.perms ? root.perms.label.toUpperCase() : ""
                        }
                        Rectangle {
                            width: parent.width; height: tCol.implicitHeight + 24
                            color: !root.perms ? "transparent"
                                : root.perms.trust === "high" ? Theme.fade(Theme.teal, 0.12)
                                : root.perms.trust === "low" ? Theme.fade(Theme.danger, 0.14)
                                : Theme.fade(Theme.gold, 0.12)
                            border.width: 1
                            border.color: !root.perms ? Theme.lineA(0.2) : root.perms.trust === "high" ? Theme.teal : root.perms.trust === "low" ? Theme.danger : Theme.gold
                            Column {
                                id: tCol; anchors.fill: parent; anchors.margins: 12; spacing: 4
                                Text { width: parent.width; wrapMode: Text.Wrap; text: root.perms ? root.perms.summary : ""; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
                                Repeater {
                                    model: root.perms ? (root.perms.reasons || []) : []
                                    Text { required property string modelData; width: parent.width; wrapMode: Text.Wrap; text: "· %1".arg(modelData); color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 12 }
                                }
                            }
                        }
                        Repeater {
                            model: root.perms ? (root.perms.items || []) : []
                            Rectangle {
                                id: pCard
                                required property var modelData
                                width: parent.width; height: pCol.implicitHeight + 16
                                color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.12)
                                Column {
                                    id: pCol; anchors.fill: parent; anchors.margins: 8; spacing: 4
                                    Check {
                                        visible: pCard.modelData.editable
                                        width: parent.width
                                        checked: !!pCard.modelData.active
                                        tint: pCard.modelData.risk === "critical" || pCard.modelData.risk === "high" ? Theme.danger : Theme.teal
                                        text: pCard.modelData.modified ? "%1 (CAMBIADO)".arg(pCard.modelData.title) : pCard.modelData.title
                                        onToggled: root.app.togglePermission(root.d.id, pCard.modelData.key, !pCard.modelData.active)
                                    }
                                    Text {
                                        visible: !pCard.modelData.editable
                                        width: parent.width; elide: Text.ElideRight
                                        text: pCard.modelData.title
                                        color: pCard.modelData.risk === "critical" || pCard.modelData.risk === "high" ? Theme.danger : Theme.cream
                                        font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold
                                    }
                                    Text {
                                        x: pCard.modelData.editable ? 27 : 0
                                        width: parent.width - x; wrapMode: Text.Wrap
                                        text: pCard.modelData.detail
                                        color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11
                                    }
                                }
                            }
                        }
                        TextButton {
                            visible: !!root.perms && root.perms.editable && root.perms.hasChanges
                            text: "RESTABLECER PERMISOS ORIGINALES"
                            onClicked: root.app.resetPermissions(root.d.id)
                        }
                    }
                }
            }

            // ── Programas parecidos ──
            Column {
                readonly property var simList: root.d.similar || []
                visible: simList.length > 0
                width: parent.width; spacing: 12
                SectionTitle { width: parent.width; text: "PROGRAMAS PARECIDOS" }
                Item {
                    width: parent.width; height: root.gridH(parent.simList.length, root.simCols, 168)
                    Repeater {
                        model: parent.parent.simList
                        AppTile {
                            required property var modelData
                            required property int index
                            x: root.cellX(index, root.simCols, parent.width)
                            y: Math.floor(index / root.simCols) * (168 + Theme.gutter)
                            width: root.cellW(index, root.simCols, parent.width); height: 168
                            app: root.app; item: modelData
                            onClicked: root.app.openApp(modelData)
                        }
                    }
                }
            }
        }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
