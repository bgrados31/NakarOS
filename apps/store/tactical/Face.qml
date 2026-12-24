import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// Tactical face (angular, for the Valorant theme): Header bar with STORE plate, uppercase sub-navigation,
// integrated search, sharp blocks, and colors always from Theme (0 % CPU while idle).
Item {
    id: face
    required property var app
    readonly property Item behind: face
    readonly property real middleX: width / 2
    readonly property bool compact: width < 520
    readonly property bool navHidden: !!app.detailCard
    readonly property bool inlineSearch: head.freeWidth >= 340
    readonly property bool dropSearch: !inlineSearch && (app.searchOpen || app.searching)
    readonly property real topH: 40 + (dropSearch ? 40 : 0) + (navHidden ? 0 : 44) + (recStrip.visible ? recStrip.height : 0)
    readonly property string page: app.detailCard ? "entry" : app.searching ? "search" : app.page
    function toastY(h) { return height - h - (jobCard.visible ? jobCard.height + Theme.rim + 8 : Theme.rim + 8); }
    function focusSearch(t) {
        const fld = inlineSearch ? searchField : narrowSearchField;
        fld.input.forceActiveFocus();
        if (t) {
            fld.text = t;
            fld.input.cursorPosition = fld.text.length;
        } else {
            fld.input.selectAll();
        }
    }

    // Angular theme background
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.pageTop }
            GradientStop { position: 1; color: Theme.pageLow }
        }
    }
    Shape {
        anchors.fill: parent
        opacity: 0.45
        ShapePath {
            strokeWidth: 1; strokeColor: Theme.lineA(0.06); fillColor: "transparent"
            PathSvg { path: "M" + face.width * 0.56 + " 0 L" + face.width * 0.08 + " " + face.height + " M" + face.width * 1.04 + " " + face.height * 0.14 + " L" + face.width * 0.62 + " " + face.height }
        }
    }

    // ── Top bar (uses Header from Nakar.Parts) ──
    Item {
        id: topBar
        width: parent.width; height: 40; z: 50

        Rectangle { anchors.fill: parent; color: Theme.navA(0.72) }
        MouseArea {
            anchors.fill: parent
            onPressed: face.app.startSystemMove()
            onDoubleClicked: face.app.maximized = !face.app.maximized
        }

        Header {
            id: head
            anchors.fill: parent
            title: "TIENDA"
            back: face.app.canGoBack
            canFull: face.width >= 260
            trail: head.freeWidth < 460 ? ""
                : (face.app.detailCard ? face.app.appName
                    : face.app.activeCollection ? face.app.activeCollection.title
                    : face.app.searching ? ("BUSCAR / %1".arg(face.app.query.trim()))
                    : (Menus.tabs.find(t => t.id === face.app.page)?.upper || "DESTACADO")).toUpperCase()
            onBackClicked: face.app.goBack()
            onFullClicked: face.app.toggleFull()
            onCloseClicked: face.app.quit()
        }

        // Controls on the right of Header's free space: search (if it fits) + More button
        Item {
            id: rightTools
            readonly property real rightEdge: head.freeX + head.freeWidth
            readonly property real fieldW: Math.min(280, Math.max(160, head.freeWidth * 0.34))
            x: face.inlineSearch ? rightEdge - fieldW - moreBtn.width - 6 : rightEdge - magBtn.width - moreBtn.width - 6
            width: rightEdge - x
            height: 40

            TextField {
                id: searchField
                visible: face.inlineSearch
                x: 0; y: 6
                width: rightTools.fieldW; height: 28
                icon: "search"
                hint: width < 180 ? "BUSCAR" : "BUSCAR APPS, PHOTOSHOP…"
                text: face.app.query
                onAccepted: {
                    const items = face.app.searchRes.items || [];
                    if (items.length > 0) face.app.openApp(items[0]);
                    else face.app.refocus();
                }
                onCancelled: {
                    if (text) face.app.setQuery("");
                    else face.app.clearSearch();
                }
                Connections {
                    target: searchField.input
                    function onTextEdited() { face.app.setQuery(searchField.text); }
                }
                Connections {
                    target: face.app
                    function onQueryChanged() { if (searchField.text !== face.app.query) searchField.text = face.app.query; }
                }
                Item {
                    visible: searchField.text !== ""
                    anchors.right: parent.right; width: 26; height: parent.height
                    VIcon { anchors.centerIn: parent; name: "close"; size: 10; color: clrMa.containsMouse ? Theme.white : Theme.creamA(0.7) }
                    MouseArea { id: clrMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.clearSearch() }
                }
            }

            BarButton {
                id: magBtn
                visible: !face.inlineSearch && (!face.app.canGoBack || head.freeWidth >= width + moreBtn.width + 6)      // with the back arrow it may not fit
                x: 0; anchors.verticalCenter: parent.verticalCenter
                icon: "search"; on: face.dropSearch; tip: "Buscar · Ctrl+F"
                onActivated: if (face.dropSearch) face.app.clearSearch(); else face.app.focusSearch("")
            }

            BarButton {
                id: moreBtn
                anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
                icon: "gear"; tip: "Más opciones"
                onActivated: from => face.app.menu.openFrom(from, Menus.moreMenu(face.app), true)
            }
        }
    }

    // ── Search in narrow windows (without overlapping the STORE plate) ──
    Rectangle {
        id: narrowSearchBar
        visible: face.dropSearch
        y: 40; width: parent.width; height: 40; z: 48
        color: Theme.navA(0.86)
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.lineA(0.1) }
        TextField {
            id: narrowSearchField
            x: Theme.rim; y: 6
            width: parent.width - 2 * Theme.rim; height: 28
            icon: "search"
            hint: "BUSCAR APPS…"
            text: face.app.query
            onAccepted: {
                const items = face.app.searchRes.items || [];
                if (items.length > 0) face.app.openApp(items[0]);
                else face.app.refocus();
            }
            onCancelled: {
                if (text) face.app.setQuery("");
                else face.app.clearSearch();
            }
            Connections {
                target: narrowSearchField.input
                function onTextEdited() { face.app.setQuery(narrowSearchField.text); }
            }
            Connections {
                target: face.app
                function onQueryChanged() { if (narrowSearchField.text !== face.app.query) narrowSearchField.text = face.app.query; }
            }
            Item {
                anchors.right: parent.right; width: 26; height: parent.height
                VIcon { anchors.centerIn: parent; name: "close"; size: 10; color: nClrMa.containsMouse ? Theme.white : Theme.creamA(0.7) }
                MouseArea { id: nClrMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.clearSearch() }
            }
        }
    }

    // ── Uppercase sub-navigation ──
    Item {
        id: nav
        visible: !face.navHidden
        y: 40 + (face.dropSearch ? 40 : 0); width: parent.width; height: 44; z: 45
        readonly property int tier: width >= 720 ? 0 : width >= 440 ? 1 : 2
        Rectangle { anchors.fill: parent; color: Theme.navA(0.55) }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.lineA(0.08) }
        Row {
            anchors.centerIn: parent
            spacing: nav.tier === 0 ? 24 : nav.tier === 1 ? 12 : 8
            Repeater {
                model: Menus.tabs
                Item {
                    id: nTab
                    required property var modelData
                    readonly property bool on: face.app.page === modelData.id && !face.app.searching
                    readonly property bool hot: nMa.containsMouse
                    readonly property int badgeN: modelData.id === "updates" ? (face.app.updatesData.items || []).length
                        : modelData.id === "downloads" ? face.app.activeJobCount
                        : modelData.id === "library" ? ((face.app.installedData.counters && face.app.installedData.counters.all) || 0) : 0
                    width: nav.tier === 2 ? 40 : nRow.implicitWidth + 8
                    height: nav.height
                    Row {
                        id: nRow; anchors.centerIn: parent; spacing: 6
                        VIcon { visible: nav.tier === 2; anchors.verticalCenter: parent.verticalCenter; name: nTab.modelData.icon; size: 17; color: nTab.on || nTab.hot ? Theme.white : Theme.creamA(0.6) }
                        Text {
                            visible: nav.tier < 2; anchors.verticalCenter: parent.verticalCenter
                            text: nav.tier === 0 ? nTab.modelData.upper : nTab.modelData.shortUpper
                            color: nTab.on || nTab.hot ? Theme.white : Theme.creamA(0.62)
                            font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 1
                        }
                        Text {
                            visible: nav.tier === 0 && nTab.badgeN > 0
                            anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: -3
                            text: String(nTab.badgeN)
                            color: nTab.modelData.id === "updates" || nTab.modelData.id === "downloads" ? Theme.gold : Theme.creamA(0.55)
                            font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold
                        }
                    }
                    Rectangle {
                        visible: nav.tier > 0 && (nTab.modelData.id === "updates" || nTab.modelData.id === "downloads") && nTab.badgeN > 0
                        x: parent.width - 8; y: 10; width: 6; height: 6; rotation: 45; color: Theme.gold
                    }
                    Rectangle {
                        anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
                        width: nTab.on ? parent.width : nTab.hot ? Math.round(parent.width * 0.5) : 0; height: 2
                        color: nTab.on ? Theme.red : Theme.cream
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
        y: 40 + (face.dropSearch ? 40 : 0) + (face.navHidden ? 0 : 44); width: parent.width; height: recFlow.implicitHeight + 16; z: 44
        color: Theme.fade(Theme.gold, 0.16)
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.fade(Theme.gold, 0.45) }
        Flow {
            id: recFlow
            x: Theme.rim; y: 8; width: parent.width - 2 * Theme.rim; spacing: 12
            Text {
                width: parent.width < 460 ? parent.width : Math.max(180, parent.width - 240)
                wrapMode: Text.Wrap; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
                text: face.app.status.recovery
                    ? "OPERACIÓN INTERRUMPIDA («%1»). CONVIENE REPARAR LO INSTALADO.".arg(face.app.status.recovery.name) : ""
            }
            TextButton { text: "REPARAR"; filled: true; onClicked: face.app.recover("repair") }
            TextButton { text: "DESCARTAR"; onClicked: face.app.recover("discard") }
        }
    }

    // ── Contenido ──
    Item {
        x: 0; y: face.topH; width: parent.width; height: Math.max(0, parent.height - y)
        Loader { anchors.fill: parent; active: face.app.ready; visible: face.page === "start"; sourceComponent: Cover { app: face.app } }
        Loader { anchors.fill: parent; active: visible || !!item; visible: face.page === "explore"; sourceComponent: Explore { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "library"; sourceComponent: Library { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "updates"; sourceComponent: Updates { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "downloads"; sourceComponent: Downloads { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "search"; sourceComponent: Search { app: face.app } }
        Loader { anchors.fill: parent; active: visible; visible: face.page === "entry"; sourceComponent: Entry { app: face.app } }
    }

    // ── Floating active job card (bottom-right corner) ──
    Rectangle {
        id: jobCard
        readonly property var cur: face.app.queueData.current
        visible: !!cur && face.app.page !== "downloads" && !(face.page === "entry" && face.app.detailCard && cur.id === face.app.detailCard.id)
        anchors.right: parent.right; anchors.rightMargin: Theme.rim
        anchors.bottom: parent.bottom; anchors.bottomMargin: Theme.rim
        width: Math.min(340, parent.width - 2 * Theme.rim); height: 76; z: 60
        color: Theme.panel; border.width: 1; border.color: Theme.teal
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go("downloads") }
        Column {
            anchors.fill: parent; anchors.margins: 12; spacing: 6
            Row {
                width: parent.width; spacing: 8
                Text {
                    width: parent.width - 28; elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter
                    text: jobCard.cur ? "%1 · %2".arg(FS.opVerb(jobCard.cur.op).toUpperCase()).arg(jobCard.cur.name.toUpperCase()) : ""
                    color: Theme.white; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.6
                }
                Item {
                    width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter
                    VIcon { anchors.centerIn: parent; name: "close"; size: 10; color: jobClr.containsMouse ? Theme.white : Theme.danger }
                    MouseArea { id: jobClr; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (jobCard.cur) face.app.cancelJob(jobCard.cur.jobId) }
                }
            }
            Text {
                width: parent.width; elide: Text.ElideRight
                text: jobCard.cur ? [
                    jobCard.cur.phase,
                    jobCard.cur.progress >= 0 ? "%1 %".arg(Math.round(jobCard.cur.progress)) : "",
                    FS.speed(jobCard.cur.speed)
                ].filter(Boolean).join(" · ") : ""
                color: Theme.creamA(0.75); font.family: Theme.ui; font.pixelSize: 11
            }
            Bar {
                width: parent.width; height: 4; tint: Theme.teal
                value: jobCard.cur && jobCard.cur.progress >= 0 ? jobCard.cur.progress / 100 : 0.35
            }
        }
    }
}
