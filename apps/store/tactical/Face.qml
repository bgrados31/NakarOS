import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Angular store face: dark bar with red slanted plate, breadcrumb, integrated search,
// centered sub-navigation with cream rule, sharp blocks, and colors from Theme.
Item {
    id: face
    required property var app
    readonly property Item behind: face
    readonly property real middleX: width / 2
    readonly property bool compact: width < 480
    readonly property bool tight: width < 200
    readonly property real barRoom: width - winBtns.width - moreBtn.width - (tight ? 4 : 20)
    readonly property bool showBack: app.canGoBack && barRoom >= 26
    readonly property bool wideField: barRoom >= 540
    readonly property bool fieldShown: wideField || app.searchOpen
    readonly property bool navShown: height >= 220
    readonly property real topH: 40 + (navShown ? 44 : 0) + (recStrip.visible ? recStrip.height : 0)
    readonly property string page: app.detailCard ? "entry" : app.searching ? "search" : app.page
    readonly property string currentSectionName: {
        const t = Menus.tabs.find(x => x.id === app.page);
        return (t ? (t.id === "start" ? qsTr("Featured") : t.id === "library" ? qsTr("Library") : t.label) : qsTr("Featured")).toUpperCase();
    }
    readonly property string trailText: app.detailCard
        ? (currentSectionName + "  /  " + (app.appName || "").toUpperCase())
        : app.activeCollection ? (currentSectionName + "  /  " + app.activeCollection.title.toUpperCase())
        : app.searching ? (qsTr("Search").toUpperCase() + "  /  «" + app.query.trim().toUpperCase() + "»")
        : currentSectionName

    function toastY(h) { return height - h - (jobCard.visible ? jobCard.height + 24 : 24); }
    function focusSearch(t) {
        searchInput.forceActiveFocus();
        if (t) {
            searchInput.text = t;
            searchInput.cursorPosition = searchInput.text.length;
        } else {
            searchInput.selectAll();
        }
    }

    // Store page background: deep navy with soft top light
    Rectangle { anchors.fill: parent; color: Theme.pageLow }
    Rectangle {
        width: parent.width
        height: Math.min(420, parent.height * 0.5)
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.pageTop }
            GradientStop { position: 1; color: "transparent" }
        }
    }

    // ── Top bar ──
    Item {
        id: topBar
        width: parent.width
        height: 40
        z: 50

        Rectangle { anchors.fill: parent; color: ST.bar(Theme) }
        MouseArea {
            anchors.fill: parent
            onPressed: face.app.startSystemMove()
            onDoubleClicked: face.app.maximized = !face.app.maximized
        }

        // Red slanted title plate
        Shape {
            id: plate
            visible: width >= 56 && !(face.app.searchOpen && !face.wideField)
            width: Math.min(face.width < 300 ? 66 : face.compact ? 160 : 200, Math.max(0, face.barRoom - (face.showBack ? 36 : 0) - 44))
            height: parent.height
            ShapePath {
                strokeWidth: -1
                fillColor: Theme.red
                PathSvg { path: "M0 0 H" + plate.width + " L" + (plate.width - 20) + " 40 H0 Z" }
            }
            Row {
                x: 22
                anchors.verticalCenter: parent.verticalCenter
                spacing: 10
                VIcon { anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: 22; color: Theme.nav }
                Text {
                    visible: plate.width >= 140
                    anchors.verticalCenter: parent.verticalCenter
                    anchors.verticalCenterOffset: 2
                    text: qsTr("Store").toUpperCase()
                    color: Theme.cream
                    font.family: Theme.display
                    font.pixelSize: face.compact ? 28 : 34
                }
            }
        }

        // Back arrow + breadcrumb trail
        Row {
            id: trail
            x: plate.visible ? plate.width + 6 : face.tight ? 6 : 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 10
            readonly property real avail: (face.fieldShown ? searchBox.x : searchBtn.x) - x - 12
            Item {
                visible: face.showBack
                width: 18; height: 18
                anchors.verticalCenter: parent.verticalCenter
                Shape {
                    anchors.fill: parent
                    ShapePath {
                        strokeWidth: 2
                        strokeColor: backMouse.containsMouse ? Theme.white : Theme.creamA(0.85)
                        fillColor: "transparent"
                        capStyle: ShapePath.FlatCap
                        joinStyle: ShapePath.MiterJoin
                        PathSvg { path: "M16 9 H3 M9 3 L3 9 L9 15" }
                    }
                }
                MouseArea { id: backMouse; anchors.fill: parent; anchors.margins: -8; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.goBack() }
            }
            Text {
                visible: trail.avail - (face.showBack ? 28 : 0) >= 60 && !(face.app.searchOpen && !face.wideField)
                width: Math.min(implicitWidth, Math.max(0, trail.avail - (face.showBack ? 28 : 0)))
                elide: Text.ElideRight
                anchors.verticalCenter: parent.verticalCenter
                text: "▸  " + face.trailText
                color: Theme.creamA(0.85)
                font.family: Theme.ui
                font.pixelSize: 12
                font.weight: Font.Medium
                font.letterSpacing: 1
            }
        }

        // Integrated dark search box
        Rectangle {
            id: searchBox
            visible: face.fieldShown
            readonly property real want: face.wideField ? Math.min(340, face.barRoom * 0.36) : Math.max(80, face.barRoom - (face.showBack ? 40 : 0) - 16)
            x: face.barRoom - want
            y: 6
            width: want
            height: 28
            color: Theme.fade(ST.bar(Theme), 0.85)
            border.width: 1
            border.color: searchInput.activeFocus ? Theme.creamA(0.7) : Theme.lineA(0.14)
            VIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: "search"; size: 13; color: Theme.creamA(0.7) }
            TextInput {
                id: searchInput
                x: 30
                width: Math.max(20, parent.width - 58)
                anchors.verticalCenter: parent.verticalCenter
                clip: true
                text: face.app.query
                onTextEdited: face.app.setQuery(text)
                color: Theme.cream
                selectionColor: Theme.red
                selectedTextColor: Theme.white
                font.family: Theme.ui
                font.pixelSize: 13
                font.weight: Font.Medium
                Keys.onEscapePressed: {
                    if (text) face.app.setQuery("");
                    else face.app.clearSearch();
                }
                Keys.onReturnPressed: {
                    const items = face.app.searchRes.items || [];
                    if (items.length > 0) face.app.openApp(items[0]);
                    else face.app.refocus();
                }
                Keys.onDownPressed: face.app.refocus()
                Connections {
                    target: face.app
                    function onQueryChanged() { if (searchInput.text !== face.app.query) searchInput.text = face.app.query; }
                }
                Text {
                    visible: !searchInput.text
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    elide: Text.ElideRight
                    text: searchBox.width < 200 ? qsTr("Search").toUpperCase() : qsTr("Search apps").toUpperCase()
                    color: Theme.muted
                    font.family: Theme.ui
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                    font.letterSpacing: 0.8
                }
            }
            Item {
                visible: searchInput.text !== "" || (face.app.searchOpen && !face.wideField)
                anchors.right: parent.right
                width: 28; height: 28
                VIcon { anchors.centerIn: parent; name: "plus"; rotation: 45; size: 14; color: clearMouse.containsMouse ? Theme.white : Theme.creamA(0.7) }
                MouseArea {
                    id: clearMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (searchInput.text) face.app.setQuery("");
                        else face.app.clearSearch();
                    }
                }
            }
        }

        // Narrow window: magnifier icon opens inline search box
        Item {
            id: searchBtn
            visible: !face.fieldShown && face.barRoom >= 100
            x: face.barRoom - width
            width: 36; height: 40
            VIcon { anchors.centerIn: parent; name: "search"; size: 16; color: magMouse.containsMouse ? Theme.white : Theme.cream }
            MouseArea { id: magMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.focusSearch("") }
        }

        // More options menu button
        Item {
            id: moreBtn
            visible: face.width >= 150
            anchors.right: winBtns.left
            anchors.rightMargin: 2
            anchors.verticalCenter: parent.verticalCenter
            width: 34; height: 36
            VIcon { anchors.centerIn: parent; name: "gear"; size: 16; color: moreMa.containsMouse ? Theme.white : Theme.creamA(0.85) }
            MouseArea { id: moreMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.menu.openFrom(moreBtn, Menus.moreMenu(face.app), true) }
            Tip { shown: moreMa.containsMouse; text: qsTr("More options") }
        }

        // Window buttons
        Row {
            id: winBtns
            anchors.right: parent.right
            anchors.rightMargin: face.tight ? 2 : 10
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            WindowButton { visible: face.width >= 100; kind: "full"; onClicked: face.app.toggleFull() }
            WindowButton { kind: "close"; onClicked: face.app.quit() }
        }
    }

    // ── Centered sub-navigation bar (always shown when height permits, including detail page) ──
    Item {
        id: nav
        visible: face.navShown
        y: 40
        width: parent.width
        height: 44
        z: 45
        readonly property int mode: width >= 700 ? 0 : width >= 420 ? 1 : 2
        Rectangle { anchors.fill: parent; color: Theme.fade(ST.bar(Theme), 0.55) }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.lineA(0.08) }
        Row {
            anchors.centerIn: parent
            spacing: nav.mode === 0 ? 34 : nav.mode === 1 ? 18 : 10
            Repeater {
                model: [
                    { id: "start", name: qsTr("Featured").toUpperCase(), shortName: qsTr("Home").toUpperCase(), icon: "home" },
                    { id: "explore", name: qsTr("Browse").toUpperCase(), shortName: qsTr("Browse").toUpperCase(), icon: "grid" },
                    { id: "library", name: qsTr("Library").toUpperCase(), shortName: qsTr("My apps").toUpperCase(), icon: "folder" },
                    { id: "updates", name: qsTr("Updates").toUpperCase(), shortName: qsTr("Update").toUpperCase(), icon: "restart" },
                    { id: "downloads", name: qsTr("Downloads").toUpperCase(), shortName: qsTr("Queued").toUpperCase(), icon: "download" }
                ]
                delegate: Item {
                    id: nTab
                    required property var modelData
                    readonly property bool on: face.app.page === modelData.id && !face.app.searching
                    readonly property bool hot: nMa.containsMouse
                    readonly property int badgeN: modelData.id === "updates" ? (face.app.updatesData.items || []).length
                        : modelData.id === "downloads" ? face.app.activeJobCount
                        : modelData.id === "library" ? ((face.app.installedData.counters && face.app.installedData.counters.all) || 0) : 0
                    readonly property bool warnBadge: modelData.id === "updates" || modelData.id === "downloads"
                    width: nav.mode === 2 ? 40 : nLbl.implicitWidth + (nCnt.visible ? nCnt.implicitWidth + 6 : 0)
                    height: nav.height
                    Row {
                        anchors.centerIn: parent
                        spacing: 6
                        VIcon {
                            visible: nav.mode === 2
                            anchors.verticalCenter: parent.verticalCenter
                            name: nTab.modelData.icon
                            size: 18
                            color: nTab.on || nTab.hot ? Theme.white : Theme.creamA(0.6)
                        }
                        Text {
                            id: nLbl
                            visible: nav.mode < 2
                            anchors.verticalCenter: parent.verticalCenter
                            text: nav.mode === 0 ? nTab.modelData.name : nTab.modelData.shortName
                            color: nTab.on || nTab.hot ? Theme.white : Theme.creamA(0.6)
                            font.family: Theme.ui
                            font.pixelSize: 14
                            font.weight: Font.DemiBold
                            font.letterSpacing: 1
                        }
                        Text {
                            id: nCnt
                            visible: nav.mode === 0 && nTab.badgeN > 0
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.verticalCenterOffset: -4
                            text: String(nTab.badgeN)
                            color: nTab.warnBadge ? ST.amber(Theme) : Theme.creamA(0.55)
                            font.family: Theme.ui
                            font.pixelSize: 11
                            font.weight: Font.Bold
                        }
                    }
                    // Amber dot when updates/jobs are waiting in compact/icon tiers
                    Rectangle {
                        visible: nav.mode > 0 && nTab.warnBadge && nTab.badgeN > 0
                        x: parent.width - 8; y: 10
                        width: 6; height: 6; radius: 3
                        color: ST.amber(Theme)
                    }
                    // Cream underline on active tab
                    Rectangle {
                        anchors.bottom: parent.bottom
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: nTab.on ? parent.width : nTab.hot ? parent.width * 0.5 : 0
                        height: 2
                        color: Theme.cream
                        Behavior on width { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
                    }
                    MouseArea { id: nMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go(nTab.modelData.id) }
                }
            }
        }
    }

    // ── Interrupted operation banner on open ──
    Rectangle {
        id: recStrip
        visible: !!face.app.status.recovery
        y: 40 + (face.navShown ? 44 : 0)
        width: parent.width
        height: recFlow.implicitHeight + 16
        z: 44
        color: Theme.fade(ST.amber(Theme), 0.14)
        Rectangle { width: 4; height: parent.height; color: ST.amber(Theme) }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.fade(ST.amber(Theme), 0.4) }
        Flow {
            id: recFlow
            x: 24; y: 8
            width: parent.width - 48
            spacing: 12
            Text {
                width: parent.width < 460 ? parent.width : Math.max(180, parent.width - 260)
                wrapMode: Text.Wrap
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 12
                font.weight: Font.DemiBold
                text: face.app.status.recovery
                    ? qsTr("Something was interrupted") + " («%1»)".arg(face.app.status.recovery.name) : ""
            }
            CreamButton { height: 34; text: qsTr("Repair").toUpperCase(); onClicked: face.app.recover("repair") }
            CreamButton { height: 34; dark: true; text: qsTr("Cancel").toUpperCase(); onClicked: face.app.recover("discard") }
        }
    }

    // ── Page content ──
    Item {
        x: 0
        y: face.topH
        width: parent.width
        height: Math.max(0, parent.height - y)
        Loader { anchors.fill: parent; active: face.app.ready; visible: face.page === "start"; sourceComponent: Cover { app: face.app } }
        Loader { anchors.fill: parent; active: visible || !!item; visible: face.page === "explore"; sourceComponent: Explore { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "library"; sourceComponent: Library { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "updates"; sourceComponent: Updates { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "downloads"; sourceComponent: Downloads { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "search"; sourceComponent: Search { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "entry"; sourceComponent: Entry { app: face.app } }
    }

    // ── Floating active job card (bottom-right corner, JobCard style) ──
    Rectangle {
        id: jobCard
        readonly property var cur: face.app.queueData.current
        visible: !!cur && face.app.page !== "downloads" && !(face.page === "entry" && face.app.detailCard && cur.id === face.app.detailCard.id)
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 12
        width: Math.min(420, parent.width - 24)
        height: 74
        z: 60
        color: Theme.fade(ST.bar(Theme), 0.96)
        border.width: 1
        border.color: Theme.lineA(0.16)
        Rectangle { width: 4; height: parent.height; color: Theme.teal }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go("downloads") }
        AppArt {
            x: 16; y: 17
            width: 40; height: 40
            app: face.app
            sourceUrl: jobCard.cur ? (jobCard.cur.icon || "") : ""
            fallbackText: jobCard.cur ? (jobCard.cur.name || "?") : ""
            diamondFallback: true
            tint: Theme.teal
        }
        Column {
            x: 68; y: 13
            width: parent.width - x - 48
            spacing: 2
            Text {
                width: parent.width; elide: Text.ElideRight
                text: jobCard.cur ? (FS.opVerb(jobCard.cur.op) + " " + jobCard.cur.name).toUpperCase() : ""
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 13
                font.weight: Font.Bold
                font.letterSpacing: 0.8
            }
            Text {
                width: parent.width; elide: Text.ElideRight
                text: jobCard.cur ? [
                    (jobCard.cur.phase || qsTr("Working")).toUpperCase(),
                    jobCard.cur.progress >= 0 ? "%1 %".arg(Math.round(jobCard.cur.progress)) : "",
                    FS.speed(jobCard.cur.speed)
                ].filter(Boolean).join("  ·  ") : ""
                color: Theme.creamA(0.7)
                font.family: Theme.ui
                font.pixelSize: 11
                font.weight: Font.DemiBold
                font.letterSpacing: 0.6
            }
        }
        Item {
            x: parent.width - 42; y: 18
            width: 32; height: 32
            VIcon { anchors.centerIn: parent; name: "plus"; rotation: 45; size: 15; color: jobClr.containsMouse ? Theme.red : Theme.creamA(0.6) }
            MouseArea { id: jobClr; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (jobCard.cur) face.app.cancelJob(jobCard.cur.jobId) }
        }
        Item {
            x: 68; y: 56
            width: parent.width - x - 16
            height: 3
            Rectangle { anchors.fill: parent; color: Theme.lineA(0.12) }
            Rectangle {
                width: parent.width * (jobCard.cur && jobCard.cur.progress >= 0 ? Math.max(0, Math.min(1, jobCard.cur.progress / 100)) : 0.35)
                height: parent.height
                color: Theme.teal
                Behavior on width { NumberAnimation { duration: 200 } }
            }
        }
    }
}
