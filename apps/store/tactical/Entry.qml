import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// App detail page: tier-colored diamond emblem, gold category tag, large display title,
// 2-column layout (left: 16:9 screenshot carousel with chevron diamond arrows, thumbnails,
// description, release notes, permissions; right: CreamButton actions, right-aligned facts table,
// teal links), and similar apps grid below.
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
    readonly property var tier: ST.tierOf(d.category || "", Theme)
    readonly property bool wide: width >= 860
    readonly property bool low: height < 420
    readonly property real side: width < 500 ? 12 : 30
    readonly property real gap: 14
    readonly property real availW: Math.max(100, width - 2 * side)
    readonly property int simCols: Math.max(1, Math.floor((availW + gap) / (240 + gap)))

    property int shotIdx: 0
    property string lastAppId: ""
    onDChanged: { if ((d.id || "") !== lastAppId) { shotIdx = 0; flick.contentY = 0; lastAppId = d.id || ""; } }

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
            y: 22
            width: root.availW
            spacing: 22

            // ── Header with tier diamond emblem ──
            Item {
                id: head
                width: parent.width
                height: Math.max(root.low ? 64 : root.width < 520 ? 86 : 110, hText.implicitHeight + 10)
                Item {
                    id: emblem
                    visible: root.width >= 420
                    width: head.height
                    height: head.height
                    anchors.verticalCenter: parent.verticalCenter
                    Rectangle {
                        anchors.centerIn: parent
                        width: Math.round(parent.width * 0.68)
                        height: width
                        rotation: 45
                        color: Qt.rgba(0, 0, 0, 0.25)
                        border.width: 2
                        border.color: root.tier[2]
                    }
                    Text {
                        visible: emblemArt.status !== Image.Ready
                        anchors.centerIn: parent
                        text: (root.d.name || "?").charAt(0).toUpperCase()
                        color: Theme.cream
                        font.family: Theme.display
                        font.pixelSize: Math.round(parent.width * 0.32)
                    }
                    AppArt {
                        id: emblemArt
                        anchors.centerIn: parent
                        width: Math.round(parent.width * 0.56)
                        height: width
                        opacity: status === Image.Ready ? 1 : 0
                        app: root.app
                        sourceUrl: root.d.icon || ""
                        fallbackText: ""
                    }
                }
                Column {
                    id: hText
                    x: emblem.visible ? emblem.width + 22 : 0
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x
                    spacing: 2
                    Flow {
                        width: parent.width
                        spacing: 10
                        Rectangle {
                            visible: !!root.d.nameCategory
                            width: cChip.implicitWidth + 16
                            height: 20
                            color: Theme.gold
                            Text {
                                id: cChip
                                anchors.centerIn: parent
                                text: (root.d.nameCategory || "").toUpperCase()
                                color: "#1b1406"
                                font.family: Theme.ui
                                font.pixelSize: 11
                                font.weight: Font.Bold
                                font.letterSpacing: 0.5
                            }
                        }
                        Text {
                            height: 20; verticalAlignment: Text.AlignVCenter
                            text: FS.originLabel(root.d.origin).toUpperCase()
                            color: Theme.creamA(0.8)
                            font.family: Theme.ui
                            font.pixelSize: 12
                            font.weight: Font.Medium
                            font.letterSpacing: 1.5
                        }
                        Row {
                            visible: !!root.d.verified
                            height: 20; spacing: 4
                            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 12; color: Theme.teal }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: qsTr("Verified", "one app").toUpperCase()
                                color: Theme.teal
                                font.family: Theme.ui
                                font.pixelSize: 11
                                font.weight: Font.Bold
                                font.letterSpacing: 1
                            }
                        }
                        Text {
                            visible: !!root.d.age
                            height: 20; verticalAlignment: Text.AlignVCenter
                            text: root.d.age ? root.d.age.label.toUpperCase() : ""
                            color: Theme.creamA(0.75)
                            font.family: Theme.ui
                            font.pixelSize: 11
                            font.weight: Font.Bold
                            font.letterSpacing: 0.8
                        }
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        wrapMode: Text.WordWrap
                        maximumLineCount: root.low ? 1 : 2
                        text: (root.d.name || "").toUpperCase()
                        color: Theme.white
                        font.family: Theme.display
                        font.pixelSize: root.low ? 32 : root.width < 520 ? 40 : 58
                        lineHeight: 0.85
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        text: [root.d.developer, root.d.summary].filter(Boolean).join("  ·  ")
                        color: Theme.creamA(0.7)
                        font.family: Theme.ui
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.4
                    }
                }
            }

            // Nix / security / EOL notice
            SourceNote {
                visible: !!root.d.originNote || !!root.d.insecure || !!root.d.notFree || !!root.d.runtimeEol
                width: parent.width
                warn: !!root.d.insecure || !!root.d.notFree || !!root.d.runtimeEol
                accentColor: root.d.insecure ? Theme.danger : (root.d.notFree || root.d.runtimeEol) ? ST.amber(Theme) : Theme.violet
                title: root.d.insecure ? qsTr("Security warning (Nix)").toUpperCase()
                    : root.d.notFree ? qsTr("Proprietary (non-free)").toUpperCase()
                    : root.d.runtimeEol ? qsTr("Uses a runtime that is no longer updated").toUpperCase()
                    : FS.originLabel(root.d.origin).toUpperCase()
                body: [
                    root.d.originNote,
                    root.d.notFree ? qsTr("You will be asked to confirm before installing.") : "",
                    root.d.insecure ? (root.d.insecureNotice || qsTr("Package marked as insecure.")) : ""
                ].filter(Boolean).join("\n")
            }

            // ── Two columns (wide: left screenshots/text, right actions/facts; narrow: stacked) ──
            Item {
                width: parent.width
                readonly property real colR: root.wide ? Math.min(360, Math.round(width * 0.3)) : width
                readonly property real colL: root.wide ? width - colR - 30 : width
                height: root.wide ? Math.max(leftCol.implicitHeight, rightCol.implicitHeight) : rightCol.implicitHeight + leftCol.implicitHeight + 26

                // Right column: CreamButtons + right-aligned facts + teal links
                Column {
                    id: rightCol
                    x: root.wide ? parent.colL + 30 : 0
                    y: 0
                    width: parent.colR
                    spacing: 10

                    CreamButton {
                        width: parent.width
                        height: 62
                        icon: root.act.icon || ""
                        text: (root.act.label || qsTr("Install")).toUpperCase()
                        sub: root.act.kind === "install" && root.d.download > 0
                            ? qsTr("Download %1").arg(FS.human(root.d.download)).toUpperCase()
                            : (root.act.kind === "busy" && root.act.job && root.act.job.phase ? root.act.job.phase.toUpperCase() : "")
                        progress: root.act.progress === undefined ? -1 : root.act.progress
                        enabled: !!root.act.can
                        onClicked: root.app.primaryAction(root.d)
                    }

                    CreamButton {
                        visible: root.act.kind === "busy" && !!root.act.job
                        width: parent.width
                        height: 44
                        dark: true
                        text: qsTr("Cancel").toUpperCase()
                        onClicked: if (root.act.job) root.app.cancelJob(root.act.job.jobId)
                    }

                    Row {
                        visible: (root.act.kind === "update" || root.menuList.length > 0) && root.act.kind !== "busy"
                        width: parent.width
                        spacing: 10
                        CreamButton {
                            visible: root.act.kind === "update"
                            width: moreBtn.visible ? Math.floor((parent.width - 10) / 2) : parent.width
                            height: 44
                            dark: true
                            icon: "play"
                            text: qsTr("Open").toUpperCase()
                            onClicked: root.app.launchApp(root.d)
                        }
                        CreamButton {
                            id: moreBtn
                            visible: root.menuList.length > 0
                            width: root.act.kind === "update" ? parent.width - Math.floor((parent.width - 10) / 2) - 10 : parent.width
                            height: 44
                            dark: true
                            text: qsTr("More options").toUpperCase() + " ▾"
                            onClicked: root.app.menu.openFrom(moreBtn, root.menuList, true)
                        }
                    }

                    Item { width: 1; height: 6 }

                    // Facts table: uppercase muted label on left, right-aligned cream value on right
                    Repeater {
                        model: {
                            const x = root.d, u = root.inst, rows = [];
                            if (!root.full) return rows;
                            rows.push([qsTr("Source").toUpperCase(), FS.originLabel(x.origin)]);
                            if (x.version || (u && u.version)) rows.push([qsTr("Version").toUpperCase(), "v" + ((u && u.version) || x.version)]);
                            if (u && u.version && x.version && u.version !== x.version) rows.push([qsTr("Update").toUpperCase(), "v" + x.version]);
                            if (!u && x.download > 0) rows.push([qsTr("Download", "noun").toUpperCase(), FS.human(x.download)]);
                            if (u && u.size > 0) rows.push([qsTr("Size").toUpperCase(), FS.human(u.size)]);
                            else if (x.installedBytes > 0) rows.push([qsTr("Size").toUpperCase(), FS.human(x.installedBytes)]);
                            if (x.popularity > 0) rows.push([qsTr("This month").toUpperCase(), FS.shortNum(x.popularity)]);
                            if (x.developer) rows.push([qsTr("Author").toUpperCase(), x.developer]);
                            if (x.license) rows.push([qsTr("License").toUpperCase(), FS.shortLicense(x.license)]);
                            if (x.age) rows.push([qsTr("Age rating").toUpperCase(), x.age.label]);
                            if (u && FS.textUsage(u)) rows.push([qsTr("Usage").toUpperCase(), FS.textUsage(u)]);
                            return rows;
                        }
                        delegate: Item {
                            id: fact
                            required property var modelData
                            readonly property bool stacked: rightCol.width < 300
                            width: rightCol.width
                            height: stacked ? 40 : 28
                            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.lineA(0.08) }
                            Text {
                                y: fact.stacked ? 4 : (parent.height - height) / 2
                                width: fact.stacked ? parent.width : Math.min(implicitWidth, Math.max(40, parent.width - factVal.width - 10))
                                elide: Text.ElideRight
                                text: fact.modelData[0]
                                color: Theme.creamA(0.6)
                                font.family: Theme.ui
                                font.pixelSize: 11
                                font.weight: Font.DemiBold
                                font.letterSpacing: 1
                            }
                            Text {
                                id: factVal
                                x: fact.stacked ? 0 : parent.width - width
                                y: fact.stacked ? 20 : (parent.height - height) / 2
                                width: fact.stacked ? parent.width : Math.min(implicitWidth, parent.width * 0.58)
                                horizontalAlignment: fact.stacked ? Text.AlignLeft : Text.AlignRight
                                elide: Text.ElideRight
                                text: fact.modelData[1]
                                color: Theme.cream
                                font.family: Theme.ui
                                font.pixelSize: 13
                                font.weight: Font.DemiBold
                            }
                        }
                    }

                    // Teal links under the facts table
                    Item { width: 1; height: 2 }
                    Repeater {
                        model: [
                            [qsTr("Website").toUpperCase() + " ›", root.d.web || ""],
                            [qsTr("Support the project").toUpperCase() + " ›", root.d.donateUrl || ""],
                            [qsTr("Report a problem").toUpperCase() + " ›", root.d.bugsUrl || ""]
                        ].filter(l => l[1])
                        delegate: Text {
                            id: link
                            required property var modelData
                            text: modelData[0]
                            color: linkMouse.containsMouse ? Theme.white : Theme.teal
                            font.family: Theme.ui
                            font.pixelSize: 12
                            font.weight: Font.Bold
                            font.letterSpacing: 1
                            MouseArea {
                                id: linkMouse
                                anchors.fill: parent
                                anchors.margins: -6
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Qt.openUrlExternally(link.modelData[1])
                            }
                        }
                    }
                }

                // Left column: screenshots, description, release notes, permissions
                Column {
                    id: leftCol
                    x: 0
                    y: root.wide ? 0 : rightCol.implicitHeight + 26
                    width: parent.colL
                    spacing: 14

                    // 16:9 screenshot stage with rotated diamond chevron arrows
                    Item {
                        id: stage
                        visible: root.shots.length > 0
                        width: parent.width
                        height: Math.round(width * 9 / 16)
                        Rectangle {
                            anchors.fill: parent
                            color: Qt.darker(Theme.nav, 1.4)
                            border.width: 1
                            border.color: Theme.lineA(0.12)
                        }
                        AppArt {
                            anchors.fill: parent
                            anchors.margins: 1
                            app: root.app
                            sourceUrl: root.shots.length ? (root.shots[Math.min(root.shotIdx, root.shots.length - 1)].full || "") : ""
                            decodeWidth: 1100
                            fillMode: Image.PreserveAspectFit
                            fallbackIcon: "image"
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.app.openLightbox(root.shots, root.shotIdx)
                        }
                        Repeater {
                            model: root.shots.length > 1 ? [-1, 1] : []
                            delegate: Item {
                                id: arr
                                required property int modelData
                                x: modelData < 0 ? 10 : stage.width - 46
                                anchors.verticalCenter: parent.verticalCenter
                                width: 36; height: 36
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: 26; height: 26
                                    rotation: 45
                                    color: aMa.containsMouse ? Theme.fade(Theme.teal, 0.25) : Theme.fade(ST.bar(Theme), 0.72)
                                    border.width: 1.5
                                    border.color: aMa.containsMouse ? Theme.teal : Theme.creamA(0.7)
                                }
                                Shape {
                                    anchors.centerIn: parent
                                    width: 8; height: 12
                                    ShapePath {
                                        strokeWidth: 2
                                        strokeColor: Theme.cream
                                        fillColor: "transparent"
                                        PathSvg { path: arr.modelData < 0 ? "M7 1 L2 6 L7 11" : "M1 1 L6 6 L1 11" }
                                    }
                                }
                                MouseArea {
                                    id: aMa
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.shotIdx = (root.shotIdx + arr.modelData + root.shots.length) % root.shots.length
                                }
                            }
                        }
                    }

                    // Thumbnail strip (120x68)
                    Row {
                        visible: root.shots.length > 1 && leftCol.width >= 300
                        spacing: 8
                        Repeater {
                            model: root.shots.slice(0, Math.max(1, Math.floor((leftCol.width + 8) / 128)))
                            delegate: Item {
                                id: th
                                required property var modelData
                                required property int index
                                width: 120; height: 68
                                Rectangle { anchors.fill: parent; color: Qt.darker(Theme.nav, 1.4) }
                                AppArt {
                                    anchors.fill: parent
                                    anchors.margins: 2
                                    app: root.app
                                    sourceUrl: th.modelData.thumb || th.modelData.full || ""
                                    decodeWidth: 240
                                    fillMode: Image.PreserveAspectCrop
                                }
                                Rectangle {
                                    anchors.fill: parent
                                    color: "transparent"
                                    border.width: th.index === root.shotIdx ? 2 : 1
                                    border.color: th.index === root.shotIdx ? Theme.teal : thMa.containsMouse ? Theme.creamA(0.7) : Theme.lineA(0.15)
                                }
                                MouseArea { id: thMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.shotIdx = th.index }
                            }
                        }
                    }

                    Item { width: 1; height: 4 }

                    // Description (left-aligned heading + thin rule)
                    Text {
                        text: qsTr("Description").toUpperCase()
                        color: Theme.cream
                        font.family: Theme.ui
                        font.pixelSize: 15
                        font.weight: Font.DemiBold
                        font.letterSpacing: 0.5
                    }
                    Rectangle { width: parent.width; height: 1; color: Theme.lineA(0.12) }
                    Text {
                        width: parent.width
                        wrapMode: Text.WordWrap
                        lineHeight: 1.3
                        textFormat: Text.PlainText
                        text: root.full ? (root.d.description || root.d.summary || qsTr("No description available.")) : qsTr("Loading…").toUpperCase()
                        color: Theme.creamA(0.88)
                        font.family: Theme.ui
                        font.pixelSize: 14
                    }

                    // Release notes
                    Column {
                        readonly property var vers: root.d.versions || []
                        visible: vers.length > 0
                        width: parent.width
                        spacing: 8
                        SectionHead { width: parent.width; title: qsTr("Release notes").toUpperCase() }
                        Repeater {
                            model: parent.vers.slice(0, 4)
                            Column {
                                required property var modelData
                                width: parent.width; spacing: 2
                                Text {
                                    text: modelData.date > 0 ? "v%1  ·  %2".arg(modelData.version).arg(FS.dateShort(modelData.date)) : "v%1".arg(modelData.version)
                                    color: Theme.gold
                                    font.family: Theme.ui
                                    font.pixelSize: 12
                                    font.weight: Font.Bold
                                    font.letterSpacing: 0.6
                                }
                                Text {
                                    visible: !!modelData.notes
                                    width: parent.width
                                    wrapMode: Text.Wrap
                                    textFormat: Text.PlainText
                                    text: modelData.notes || ""
                                    color: Theme.creamA(0.8)
                                    font.family: Theme.ui
                                    font.pixelSize: 13
                                }
                            }
                        }
                    }

                    // Permissions and trust
                    Column {
                        visible: !!root.perms && root.perms.available
                        width: parent.width
                        spacing: 10
                        SectionHead {
                            width: parent.width
                            title: qsTr("What it can access").toUpperCase()
                            extra: root.perms ? root.perms.label.toUpperCase() : ""
                        }
                        SourceNote {
                            width: parent.width
                            warn: !!root.perms && root.perms.trust !== "high"
                            accentColor: !root.perms ? Theme.teal
                                : root.perms.trust === "high" ? Theme.teal
                                : root.perms.trust === "low" ? Theme.danger
                                : ST.amber(Theme)
                            title: root.perms ? root.perms.summary.toUpperCase() : ""
                            body: root.perms ? (root.perms.reasons || []).map(r => "· " + r).join("\n") : ""
                        }
                        Repeater {
                            model: root.perms ? (root.perms.items || []) : []
                            Rectangle {
                                id: pCard
                                required property var modelData
                                width: parent.width
                                height: pCol.implicitHeight + 16
                                color: Theme.navA(0.55)
                                border.width: 1
                                border.color: Theme.lineA(0.1)
                                Column {
                                    id: pCol
                                    anchors.fill: parent
                                    anchors.margins: 8
                                    spacing: 4
                                    Check {
                                        visible: pCard.modelData.editable
                                        width: parent.width
                                        checked: !!pCard.modelData.active
                                        tint: pCard.modelData.risk === "critical" || pCard.modelData.risk === "high" ? Theme.danger : Theme.teal
                                        text: pCard.modelData.modified ? "%1 (%2)".arg(pCard.modelData.title).arg(qsTr("Modified").toUpperCase()) : pCard.modelData.title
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
                                        width: parent.width - x
                                        wrapMode: Text.Wrap
                                        text: pCard.modelData.detail
                                        color: Theme.muted
                                        font.family: Theme.ui
                                        font.pixelSize: 11
                                    }
                                }
                            }
                        }
                        CreamButton {
                            visible: !!root.perms && root.perms.editable && root.perms.hasChanges
                            height: 40
                            dark: true
                            text: qsTr("Reset to defaults").toUpperCase()
                            onClicked: root.app.resetPermissions(root.d.id)
                        }
                    }
                }
            }

            // ── Similar apps ──
            Column {
                readonly property var simList: root.d.similar || []
                visible: simList.length > 0
                width: parent.width
                spacing: 12
                SectionHead { width: parent.width; title: qsTr("Similar apps").toUpperCase() }
                Item {
                    width: parent.width
                    height: root.gridH(parent.simList.length, root.simCols, 172, root.gap)
                    Repeater {
                        model: parent.parent.simList
                        AppTile {
                            required property var modelData
                            required property int index
                            x: root.cellX(index, root.simCols, parent.width, root.gap)
                            y: Math.floor(index / root.simCols) * (172 + root.gap)
                            width: root.cellW(index, root.simCols, parent.width, root.gap)
                            height: 172
                            app: root.app
                            item: modelData
                            onClicked: root.app.openApp(modelData)
                        }
                    }
                }
            }
        }
    }

    ScrollBar { target: flick; anchors.right: parent.right; anchors.rightMargin: 2; y: 6; height: parent.height - 12 }
}
