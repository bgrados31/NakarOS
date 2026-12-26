import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Files
import ".."
import "../Menus.js" as Menus
import "Families.js" as Families

// Documents face in angular themes, modeled on the Career page: folders or pages on the left, history or document
// with its bar in the center, and summary on the right. Narrowing the window hides summary first, then left pane.
Item {
    id: face
    required property var app
    readonly property var doc: app.doc
    readonly property alias page: files
    readonly property alias paper: paper
    readonly property alias table: table
    readonly property alias writer: writer
    readonly property alias pageList: board
    readonly property alias draw: draw
    readonly property alias quick: quick
    readonly property Item behind: face
    readonly property bool home: app.mode === "home"
    readonly property bool bare: app.full && !home                 // fullscreen: document only
    readonly property bool low: height < 560                       // without the row of the file
    readonly property bool flat: height < 340                      // and without the trail, the titles and the sides
    readonly property bool showHub: width >= 1100 && !flat && !bare
    readonly property bool showLeft: width >= 760 && !flat && !bare && !app.arranging && (home || app.paged ? home || app.side !== "" : app.sheeted)
    readonly property int margin: showLeft ? Math.max(30, Math.round(width * 0.04)) : width < 200 ? 8 : 16
    readonly property int sideW: Math.round(Math.min(320, Math.max(250, width * 0.2)))
    readonly property int hubW: Math.round(Math.min(310, Math.max(250, width * 0.19)))
    readonly property int topY: bare ? 0 : flat ? 46 : low ? 100 : 168
    readonly property int cx: bare ? 0 : margin + (showLeft ? sideW + 26 : 0)
    readonly property int cw: width - cx - (bare ? 0 : margin + (showHub ? hubW + 26 : 0))
    readonly property real middleX: cx + cw / 2
    function toastY(h) { return height - h - 40; }
    readonly property int foot: bare ? 0 : flat ? 8 : 34
    function focusSearch(t) { if (home) { seek = true; homeFind.start(t); } else docFind.start(t); }
    property bool seek: false                                      // the front page: searching instead of choosing a type
    function clearSearch() { seek = false; homeFind.text = ""; docFind.text = ""; }
    function since(ms) { const n = Format.daysAgo(new Date(ms), new Date()); return n > 1 && n < 7 ? qsTr("%1 days ago").arg(n) : Format.when(ms); }
    // single click opens: it is a history list, not a folder
    function tapped(e) { app.sel.only(e.path); app.openEntry(e); }

    Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Theme.pageTop } GradientStop { position: 1; color: Theme.pageLow } } }
    Shape {
        anchors.fill: parent; opacity: 0.5
        ShapePath {
            strokeWidth: -1
            fillGradient: LinearGradient { x1: 0; y1: 0; x2: 0; y2: face.height * 0.6; GradientStop { position: 0; color: Qt.rgba(0.25, 0.33, 0.45, 0.35) } GradientStop { position: 1; color: "transparent" } }
            PathSvg { readonly property real c: face.width / 2; path: "M" + (c - 420) + " 360 L" + c + " 70 L" + (c + 420) + " 360 L" + (c + 330) + " 360 L" + c + " 150 L" + (c - 330) + " 360 Z" }
        }
    }
    Header {
        visible: !face.bare
        width: parent.width
        win: face.app; title: qsTr("Documents").toUpperCase(); back: !face.home; canFull: true
        trail: face.flat ? face.trail : ""
        onBackClicked: face.app.actions.act("home"); onFullClicked: face.app.actions.act("full"); onCloseClicked: face.app.quit()
    }
    readonly property string trail: (home ? qsTr("Recent") : app.fresh ? qsTr("New text") : Format.baseName(Format.dirName(doc.file)) + "   /   " + sortName).toUpperCase()
    Row {      // where you are, under the plate
        visible: !face.bare && !face.flat
        x: face.width < 480 ? face.margin : 56; y: 56; spacing: 10
        VIcon { anchors.verticalCenter: parent.verticalCenter; name: "tri"; size: 15; color: Theme.creamA(0.6) }
        Text { width: Math.min(implicitWidth, face.width - parent.x - 20 - face.margin); elide: Text.ElideRight; text: face.trail; color: Theme.creamA(0.85); font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Medium; font.letterSpacing: 0.5 }
    }
    readonly property string sortName: ({ pdf: qsTr("PDF document"), word: qsTr("Word document"), slides: qsTr("Presentation"), sheet: qsTr("Spreadsheet"), text: qsTr("Text") })[doc.sort] || qsTr("Document")

    // ── document header, like the player row ──
    Item {
        visible: !face.bare && !face.low
        x: face.width < 480 ? face.margin : 92; y: 92; height: 52; width: face.width - x - face.margin
        Rectangle {
            id: badge
            width: 48; height: 48; color: Families.of(face.home ? "pdf" : face.doc.sort).row; border.width: 1; border.color: Theme.creamA(0.35)
            Mini { visible: face.app.paged; app: face.app; page: 0; anchors.centerIn: parent; readonly property var z_: face.doc.sizes[0] || [1, 1.4]; height: Math.min(42, 42 * z_[1] / z_[0]); width: height * z_[0] / z_[1] }
            Item {      // your portrait, if the theme has one
                id: you
                readonly property var cut: face.home ? Theme.crest.portrait ?? null : null
                anchors.fill: parent; anchors.margins: 1; clip: true
                Image { id: photo; width: you.cut ? you.width / (you.cut.side || 1) : 0; height: implicitWidth > 0 ? width * implicitHeight / implicitWidth : 0; x: -(you.cut?.x ?? 0) * width; y: -Math.max(0, Math.min(height - you.height, (you.cut?.y ?? 0) * width)); source: you.cut?.picture ?? ""; sourceSize.width: Math.round(width * Screen.devicePixelRatio); asynchronous: true }
            }
            VIcon { visible: face.home && photo.status !== Image.Ready; anchors.centerIn: parent; name: "mark"; size: 24; color: Theme.cream }
            Title { visible: !face.home && !face.app.paged; anchors.centerIn: parent; text: (Format.ext(face.doc.file) || "txt").toUpperCase().slice(0, 4); size: 21; color: Theme.cream }
        }
        Column {
            x: 60; anchors.verticalCenter: badge.verticalCenter; width: parent.width - x; spacing: 1
            Text { id: called; width: Math.min(implicitWidth, parent.width - 30); elide: Text.ElideMiddle; textFormat: Text.PlainText; text: face.home ? qsTr("Your documents") : face.app.fresh ? qsTr("New text") : face.doc.name;
                VIcon { visible: !face.home && !face.app.fresh; anchors.left: parent.right; anchors.leftMargin: 9; anchors.verticalCenter: parent.verticalCenter; name: "copy"; size: 15; opacity: dup.containsMouse ? 1 : 0.75
                    MouseArea { id: dup; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.actions.act("copyFile") }
                    Tip { shown: dup.containsMouse; text: qsTr("Copy the file") } }
                color: Theme.white; font.family: Theme.ui; font.pixelSize: 17; font.weight: Font.DemiBold }
            Text {
                width: parent.width; elide: Text.ElideRight; color: face.app.dirty ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium
                text: face.home ? qsTr("%1 in Downloads, Documents and Desktop").arg(Format.plural(face.app.listing.all.length, qsTr("file"), qsTr("files"))) : face.app.dirty ? qsTr("Unsaved  ·  Ctrl+S") : face.doc.saving ? qsTr("Saving…") : face.doc.loading ? (face.doc.converting ? qsTr("Preparing it with LibreOffice…") : qsTr("Opening…")) : !face.doc.info ? ""
                    : [face.app.paged ? Format.plural(face.doc.pages, qsTr("page"), qsTr("pages")) : face.app.sheeted ? Format.plural(table.sheets.length, qsTr("sheet"), qsTr("sheets")) : "", face.doc.info.size ? Format.human(face.doc.info.size) : "", face.doc.info.modified ? face.since(face.doc.info.modified).toLowerCase() : ""].filter(x => x).join("  ·  ")
            }
        }
    }

    component Head: Item {
        id: head
        property string label: ""
        property string extra: ""
        property var tabs: []                    // [id, nombre]: tabs instead of the title
        property string tab: ""
        property string info: ""                 // what the (i) says
        signal picked(string id)
        height: 30
        Row {
            id: names
            spacing: 18
            Repeater {
                model: head.tabs.length ? head.tabs : [["", head.label]]
                Item {
                    id: one
                    required property var modelData
                    readonly property bool on: !head.tabs.length || modelData[0] === head.tab
                    width: word.implicitWidth; height: 26
                    Text { id: word; text: one.modelData[1]; color: one.on ? Theme.cream : over.containsMouse ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: 0.5 }
                    Rectangle { visible: head.tabs.length > 0 && one.on; y: 22; width: parent.width; height: 2; color: Theme.red }
                    MouseArea { id: over; enabled: head.tabs.length > 0; anchors.fill: parent; anchors.margins: -4; hoverEnabled: true; cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: head.picked(one.modelData[0]) }
                }
            }
        }
        Rectangle {
            visible: head.info !== ""
            anchors.right: parent.right; y: 1; width: 18; height: 18; radius: 9; color: ask.containsMouse ? Theme.cream : Theme.creamA(0.55)
            Rectangle { x: 8; y: 4; width: 2; height: 2; color: Theme.nav }
            Rectangle { x: 8; y: 7; width: 2; height: 7; color: Theme.nav }
            MouseArea { id: ask; anchors.fill: parent; anchors.margins: -4; hoverEnabled: true }
        }
        Rectangle {
            visible: ask.containsMouse
            anchors.right: parent.right; y: 26; width: 270; height: says.implicitHeight + 24; color: Theme.navA(0.97); border.width: 1; border.color: Theme.creamA(0.25)
            Text { id: says; x: 12; y: 12; width: parent.width - 24; wrapMode: Text.WordWrap; text: head.info; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; lineHeight: 1.25 }
        }
        Text { visible: names.width + implicitWidth + 16 < head.width; anchors.right: parent.right; y: 3; text: head.extra; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
        Rectangle { anchors.bottom: parent.bottom; anchors.bottomMargin: 4; width: parent.width; height: 1; color: Theme.creamA(0.14) }
    }

    // ── left: folders, pages, or sheets ──
    Item {
        id: left_
        visible: face.showLeft
        x: face.margin; y: face.topY; width: face.sideW; height: face.height - y - face.foot
        Rectangle { y: 32; width: parent.width; height: parent.height - 32; color: Theme.panel; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.05) }
        Head {
            width: parent.width
            label: (face.home ? qsTr("Folders") : qsTr("Sheets")).toUpperCase()
            tabs: face.app.paged ? [["pages", qsTr("Pages").toUpperCase()], ["index", qsTr("Outline").toUpperCase()], ["notes", qsTr("Notes").toUpperCase()]].filter(t => t[0] !== "index" || face.doc.outline.length) : []
            tab: face.app.side; extra: face.app.paged && face.sideW >= 270 ? (paper.page + 1) + " / " + face.doc.pages : ""
            onPicked: id => face.app.prefs.set("side", id)
        }
        Folders { visible: face.home; app: face.app; x: 4; y: 36; width: parent.width - 8; height: parent.height - 40 }
        PageRows { visible: face.app.paged && face.app.side === "pages"; app: face.app; x: 4; y: 36; width: parent.width - 8; height: parent.height - 40 }
        Side { visible: face.app.paged && face.app.side !== "pages"; app: face.app; x: 4; y: 36; width: parent.width - 8; height: parent.height - 40 }
        ListView {
            visible: face.app.sheeted
            x: 4; y: 36; width: parent.width - 8; height: parent.height - 40; clip: true; spacing: 4; boundsBehavior: Flickable.StopAtBounds
            model: face.app.sheeted ? table.sheets : []
            delegate: Item {
                id: tab
                required property var modelData
                required property int index
                readonly property bool on: index === table.sheet
                readonly property int found: face.doc.hits.reduce((n, h) => n + (h.sheet === index ? 1 : 0), 0)
                width: ListView.view.width; height: 64
                Rectangle { anchors.fill: parent; color: tab.on ? Theme.fade(Theme.teal, 0.2) : Theme.creamA(tabMouse.containsMouse ? 0.12 : 0.07) }
                Rectangle { width: 4; height: parent.height; color: tab.on ? Theme.teal : Theme.creamA(0.12) }
                Column {
                    x: 18; width: parent.width - 30; anchors.verticalCenter: parent.verticalCenter
                    Title { width: parent.width; elide: Text.ElideRight; text: tab.modelData.name.toUpperCase(); size: 25; color: tab.on ? Theme.teal : Theme.cream }
                    Text { text: (tab.found ? Format.plural(tab.found, qsTr("match"), qsTr("matches")) : Format.plural(tab.modelData.rows, qsTr("row"), qsTr("rows")) + "  ·  " + Format.plural(tab.modelData.cols, qsTr("column"), qsTr("columns"))).toUpperCase(); color: tab.found ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
                }
                MouseArea { id: tabMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: table.show(tab.index) }
            }
        }
    }

    // ── centro ──
    Head {
        id: midHead
        visible: !face.bare && !face.flat; z: 2
        x: face.cx; y: face.topY; width: face.cw
        label: (face.home ? qsTr("Recent") : face.app.arranging ? qsTr("Organize pages") : face.app.sheeted ? qsTr("Spreadsheet") : face.app.texted ? qsTr("Text") : qsTr("Document")).toUpperCase()
        extra: (face.home ? Format.plural(face.app.listing.total, qsTr("file"), qsTr("files")) : face.app.arranging ? (board.sel.length ? Format.plural(board.sel.length, qsTr("page selected"), qsTr("pages selected")) : qsTr("Drag pages to reorder them")) : face.app.texted ? Format.plural(writer.words, qsTr("word"), qsTr("words")) + "  ·  " + qsTr("Line %1").arg(writer.row) : "").toUpperCase()
    }
    readonly property real wellY: topY + (midHead.visible ? 34 : 0)
    Rectangle {
        id: well
        x: face.cx; y: face.wellY; width: face.cw; height: face.height - y - face.foot
        color: "transparent"
        readonly property int inset: strip.visible ? strip.height + 4 : 0
        Rectangle { anchors.fill: parent; anchors.topMargin: well.inset; color: Theme.mix(Theme.nav, "#000000", 0.16); border.width: face.bare ? 0 : 1; border.color: Qt.rgba(1, 1, 1, 0.05) }

        // bar: search, zoom, and tools
        Item {
            id: strip
            visible: !face.bare && !face.doc.trouble
            width: parent.width; height: 46; z: 4
            readonly property bool roomy: width >= 640
            Rectangle { anchors.fill: parent; color: Theme.panel }
            component Find: TextField {
                id: box
                function start(t) { input.forceActiveFocus(); if (t) text = t; input.selectAll(); }
                implicitHeight: 34; color: Theme.tile; border.width: input.activeFocus ? 1 : 0; border.color: Theme.creamA(0.5); anchors.verticalCenter: parent.verticalCenter
            }
            // the front page: the type, or a search in its place, what can be opened or created, and only what was opened today
            Row {
                visible: face.home
                x: 6; height: parent.height; spacing: 6
                Find { id: homeFind; visible: face.seek || text !== ""; width: kinds.width; hint: qsTr("Search documents"); onTextChanged: face.app.query = text; onAccepted: face.app.refocus(true); onCancelled: { text = ""; face.seek = false; face.app.refocus(); } input.Keys.onDownPressed: face.app.refocus(true) }
                DropBox {
                    id: kinds
                    visible: !homeFind.visible
                    width: Math.max(110, Math.min(300, strip.width * 0.4)); anchors.verticalCenter: parent.verticalCenter
                    text: face.app.tab === "all" ? qsTr("All types").toUpperCase() : Menus.tabs().find(t => t.id === face.app.tab).label.toUpperCase();
                    onActivated: from => face.app.menu.openFrom(from, Menus.tabs().map(t => ({ label: t.label, act: "tab:" + t.id, on: t.id === face.app.tab, key: String(t.id === "all" ? face.app.listing.all.length : t.id === "star" ? "" : face.app.listing.counts[t.id] || 0) })))
                }
                BarButton { visible: strip.width >= 230; anchors.verticalCenter: parent.verticalCenter; icon: homeFind.visible ? "close" : "search"; tip: homeFind.visible ? qsTr("Stop searching  ·  Esc") : qsTr("Search  ·  Ctrl+F"); onActivated: { if (homeFind.visible) { homeFind.text = ""; face.seek = false; face.app.refocus(); } else face.focusSearch(""); } }
                BarButton { visible: strip.width >= 190; anchors.verticalCenter: parent.verticalCenter; icon: "plus"; tip: qsTr("Open, write, or merge"); onActivated: from => face.app.menu.openFrom(from, Menus.create(face.app)) }
            }
            DiamondSwitch {
                visible: face.home && strip.width >= kinds.width + 170
                anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter
                text: strip.width >= kinds.width + 300 ? qsTr("Opened today only").toUpperCase() : ""; tip: text ? "" : qsTr("Opened today only"); on: face.app.listing.today; onToggled: face.app.listing.today = !on
            }
            // documento
            Row {
                visible: !face.home && !face.app.arranging && !face.app.marking
                x: 6; height: parent.height; spacing: 6
                Find {
                    id: docFind
                    width: Math.max(100, Math.min(260, strip.width * 0.3, strip.width - ends.width - (text ? 120 : 24))); hint: (width < 240 ? qsTr("Search") : qsTr("Find in document")).toUpperCase()
                    onTextChanged: wait.restart()
                    onAccepted: { wait.stop(); if (text !== face.now) face.app.find(text); else face.app.nextHit(1); }
                    onCancelled: { text = ""; wait.stop(); face.app.find(""); face.app.refocus(); }
                    Timer { id: wait; interval: 220; onTriggered: if (docFind.text !== face.now) face.app.find(docFind.text) }
                    Connections { target: face.app; function onModeChanged() { docFind.text = ""; wait.stop(); } }
                }
                Text { visible: docFind.text !== ""; anchors.verticalCenter: parent.verticalCenter; text: face.found.n ? (face.found.i + 1) + " / " + face.found.n : face.doc.searching ? "…" : qsTr("Nothing").toUpperCase(); color: face.found.n ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold }
                BarButton { visible: face.found.n > 1 && strip.roomy; anchors.verticalCenter: parent.verticalCenter; icon: "up"; tip: qsTr("Previous  ·  Shift+F3"); onActivated: face.app.nextHit(-1) }
                BarButton { visible: face.found.n > 1 && strip.roomy; anchors.verticalCenter: parent.verticalCenter; icon: "chev"; tip: qsTr("Next  ·  F3"); onActivated: face.app.nextHit(1) }
            }
            // anotar
            Row {
                id: inks
                visible: face.app.marking && !face.app.arranging
                x: 8; height: parent.height; spacing: strip.roomy ? 3 : 0
                readonly property var tool: face.app.tool
                Repeater { model: Menus.tools; BarButton { required property var modelData; required property int index; visible: strip.roomy || (index < 4 || index > 6) && (strip.width >= 330 || index !== 1 && index !== 2); anchors.verticalCenter: parent.verticalCenter; icon: modelData.icon; on: inks.tool.name === modelData.id; tip: inks.tool.labels[modelData.id] + "  ·  " + (index + 1); onActivated: face.app.actions.act("tool:" + modelData.id) } }
                BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "shapes"; drop: true; on: ["rect", "ellipse", "line", "arrow", "image"].indexOf(inks.tool.name) >= 0; tip: qsTr("Shapes and images"); onActivated: from => face.app.menu.openFrom(from, Menus.shapes(face.app)) }
                Repeater {
                    model: inks.tool.colored && strip.width - ends.width >= 645 ? inks.tool.colors : []
                    Item {
                        id: drop_
                        required property string modelData
                        readonly property bool on: inks.tool.color === modelData
                        width: 18; height: parent.height
                        Rectangle { anchors.centerIn: parent; width: drop_.on ? 14 : 11; height: width; rotation: 45; color: drop_.modelData; border.width: drop_.on ? 2 : 1; border.color: drop_.on ? Theme.cream : Theme.creamA(0.35) }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: face.app.actions.act("color:" + drop_.modelData) }
                    }
                }
                BarButton { visible: inks.tool.thick || inks.tool.name === "text"; anchors.verticalCenter: parent.verticalCenter; drop: true; label: inks.tool.name === "text" ? String(inks.tool.size) : qsTr("%1 pt").arg(inks.tool.width).toUpperCase(); onActivated: from => face.app.menu.openFrom(from, inks.tool.name === "text" ? Menus.letters(face.app) : Menus.widths(face.app)) }
                BarButton { visible: inks.tool.name === "sign"; anchors.verticalCenter: parent.verticalCenter; icon: strip.width >= 820 ? "" : "plus"; label: strip.width >= 820 ? qsTr("New signature").toUpperCase() : ""; tip: qsTr("New signature"); onActivated: face.app.actions.act("newSign") }
            }
            // ordenar
            Row {
                visible: face.app.arranging
                x: 8; height: parent.height; spacing: 3
                component Turn: BarButton { property string act: ""; property string name: ""; label: strip.width >= 820 ? name : ""; anchors.verticalCenter: parent ? parent.verticalCenter : undefined; onActivated: face.app.actions.act(act) }
                Turn { visible: strip.width >= 330; enabled: board.sel.length > 0; icon: "undo"; act: "pTurn:-90"; tip: qsTr("Rotate left  ·  Shift+R") }
                Turn { enabled: board.sel.length > 0; icon: "redo"; act: "pTurn:90"; tip: qsTr("Rotate right  ·  R") }
                Turn { enabled: board.sel.length > 0; icon: "copy"; name: qsTr("Duplicate").toUpperCase(); act: "pDouble"; tip: qsTr("Duplicate  ·  D") }
                Turn { enabled: board.sel.length > 0; icon: "share"; name: qsTr("Extract to new PDF").toUpperCase(); act: "pExtract"; tip: qsTr("Extract to new PDF  ·  E") }
                Turn { icon: "filePlus"; name: qsTr("Add").toUpperCase(); act: "pInsert"; tip: qsTr("Add pages  ·  U") }
                Turn { enabled: board.sel.length > 0; icon: "trash"; danger: true; name: qsTr("Remove").toUpperCase(); act: "pDelete"; tip: qsTr("Remove  ·  Del") }
            }
            Row {
                id: ends
                visible: !face.home
                anchors.right: parent.right; anchors.rightMargin: 8; height: parent.height; spacing: 2
                component Do: BarButton { property string act: ""; anchors.verticalCenter: parent ? parent.verticalCenter : undefined; onActivated: face.app.actions.act(act) }
                readonly property bool plain: !face.app.arranging && !face.app.marking
                Diamond { visible: parent.plain; anchors.verticalCenter: parent.verticalCenter; size: 26; glyph: "−"; onClicked: face.app.actions.act("zoomOut"); Tip { shown: parent.hovered; text: qsTr("Zoom out") } }
                BarButton { visible: parent.plain && strip.width >= 420; anchors.verticalCenter: parent.verticalCenter; label: qsTr("%1%").arg(face.app.paged ? paper.percent : face.app.sheeted ? Math.round(table.mag * 100) : Math.round(writer.letter / 15 * 100)); tip: face.app.paged ? qsTr("View options") : ""; onActivated: from => { if (face.app.paged) face.app.menu.openFrom(from, Menus.looks(face.app), true); else face.app.actions.act("zoom:100"); } }
                Diamond { visible: parent.plain; anchors.verticalCenter: parent.verticalCenter; size: 26; glyph: "+"; onClicked: face.app.actions.act("zoomIn"); Tip { shown: parent.hovered; text: qsTr("Zoom in") } }
                Item { visible: fit.visible; width: 6; height: 1 }
                DiamondSwitch {
                    id: fit
                    visible: parent.plain && face.app.paged && strip.width >= 560; anchors.verticalCenter: parent.verticalCenter; lights: false
                    on: paper.fit === "page"; text: strip.width < 660 || docFind.text !== "" ? "" : on ? qsTr("Fit page").toUpperCase() : paper.fit === "width" ? qsTr("Fit to width").toUpperCase() : qsTr("Fit").toUpperCase(); tip: text ? "" : qsTr("Fit to width or fit page")
                    onToggled: face.app.actions.act(paper.fit === "width" ? "fit:page" : "fit:width")
                }
                Do { visible: parent.plain && strip.width >= 520 && face.app.paged && face.doc.canEdit; icon: "pages"; tip: qsTr("Organize pages  ·  O"); act: "arrange" }
                Do { visible: parent.plain && face.app.paged && face.doc.canEdit; icon: "marker"; tip: qsTr("Annotate  ·  A"); act: "annotate" }
                Do { visible: parent.plain && strip.roomy && face.app.paged; icon: "moon"; on: face.app.night; tip: qsTr("Dark paper  ·  N"); act: "night" }
                Do { visible: parent.plain && strip.roomy && face.app.paged; icon: "twoPages"; lit: false; on: paper.pairs; tip: qsTr("Two pages  ·  D"); act: "pairs" }
                Do { visible: parent.plain && face.app.texted && writer.markdown; icon: "eye"; on: writer.preview; tip: qsTr("Preview"); act: "preview" }
                Do { visible: (face.doc.undoable || (face.app.texted && writer.undoable)) && strip.width >= (parent.plain ? 560 : 900); icon: "undo"; tip: qsTr("Undo  ·  Ctrl+Z"); act: "undo" }
                Do { visible: face.app.dirty && (parent.plain || strip.width >= 900); accent: true; label: qsTr("Save").toUpperCase(); tip: "Ctrl+S"; act: "save" }
                Do { visible: !parent.plain; label: qsTr("Done").toUpperCase(); on: true; tip: "Esc"; act: face.app.arranging ? "arrange" : "annotate" }   // untranslated
                BarButton { visible: parent.plain; anchors.verticalCenter: parent.verticalCenter; icon: "more"; tip: qsTr("More"); onActivated: from => face.app.menu.openFrom(from, Menus.more(face.app), true) }
            }
        }

        Field {
            id: files
            visible: face.home
            Component.onCompleted: face.app.listing.loose = true
            anchors.fill: parent; anchors.topMargin: well.inset; anchors.margins: 1
            app: face.app
            pad: 4; centered: false; cardW: Math.max(120, width - 16); cardH: 74; rowGap: 4; titleH: 0; groupGap: 0
            cell: Component { Slot { id: slot; field: files; MatchRow { app: face.app; entry: slot.entry } } }
        }
        Column {
            visible: face.home && face.app.listing.ready && !face.app.listing.total
            anchors.centerIn: parent; spacing: 6; width: parent.width - 40
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: face.app.query ? qsTr("No results") : face.app.listing.today ? qsTr("You haven't opened any today") : qsTr("No documents yet"); size: 40; color: Theme.creamA(0.7) }
            Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: face.app.query ? qsTr("Try another word") : face.app.listing.today ? "" : qsTr("Files you save in Documents, Downloads, or Desktop appear here automatically."); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
        }
        Paper {
            id: paper
            visible: face.app.paged && !face.app.arranging
            anchors.fill: parent; anchors.topMargin: well.inset; anchors.margins: face.bare ? 0 : 1
            app: face.app; headroom: 14; footroom: 14
            Draw { id: draw; app: face.app; paper: paper }
            SelStrip { app: face.app; paper: paper }
        }
        PageList { id: board; visible: face.app.paged && face.app.arranging; anchors.fill: parent; anchors.topMargin: well.inset; anchors.margins: 1; app: face.app; table: true; headroom: 10; footroom: 10; cell: Math.min(200, Math.max(140, width / 5)) }
        Table { id: table; visible: face.app.sheeted; anchors.fill: parent; anchors.topMargin: well.inset; anchors.bottomMargin: 30; app: face.app }
        Rectangle {
            visible: face.app.sheeted
            anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 1; height: 30; color: Theme.panel
            Text { id: cellAt; x: 14; anchors.verticalCenter: parent.verticalCenter; text: table.place; color: Theme.teal; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold }
            Text { anchors.left: cellAt.right; anchors.leftMargin: 14; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: table.several ? table.statText : table.cur ? table.cur.formula ? "=" + table.cur.formula : table.textOf(table.cur) : ""; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13 }
        }
        Writer { id: writer; visible: face.app.texted; anchors.fill: parent; anchors.topMargin: well.inset; anchors.margins: 1; anchors.bottomMargin: writer.replacing ? 44 : 1; app: face.app }
        Row {
            visible: face.app.texted && writer.replacing
            anchors.bottom: parent.bottom; anchors.bottomMargin: 7; x: 8; spacing: 8; height: 30
            TextField { id: by; width: Math.min(260, well.width * 0.4); implicitHeight: 30; hint: qsTr("Replace with…"); onAccepted: writer.swapOne(text); onCancelled: { writer.replacing = false; face.app.refocus(); } }
            BarButton { label: qsTr("Replace").toUpperCase(); enabled: writer.hit >= 0; onActivated: writer.swapOne(by.text) }
            BarButton { label: qsTr("All").toUpperCase(); enabled: writer.hits.length > 0; onActivated: writer.swapAll(by.text) }
            BarButton { icon: "close"; onActivated: { writer.replacing = false; face.app.refocus(); } }
        }
        Column {
            visible: !face.home && (!!face.doc.trouble || (face.doc.loading && late.done))
            anchors.centerIn: parent; spacing: 8; width: parent.width - 40
            Timer { id: late; property bool done: false; interval: 350; running: face.doc.loading; onRunningChanged: if (!running) done = false; onTriggered: done = true }
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: (face.doc.trouble ? face.doc.trouble.title : face.doc.converting ? qsTr("Preparing document") : qsTr("Opening")).toUpperCase(); size: 42; color: Theme.cream }
            Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: face.doc.trouble ? face.doc.trouble.text : face.doc.converting ? qsTr("First time takes a few seconds") : ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
            TextButton { visible: !!face.doc.trouble; anchors.horizontalCenter: parent.horizontalCenter; filled: true; text: face.doc.trouble && face.doc.trouble.code === "password" ? qsTr("Enter password") : qsTr("Back"); onClicked: face.doc.trouble.code === "password" ? face.app.askPassword() : face.app.goHome() }
        }
        Rectangle { visible: files.dropping || spot.containsDrag; anchors.fill: parent; color: Theme.fade(Theme.teal, 0.08); border.width: 2; border.color: Theme.teal; z: 6 }
        DropSpot { id: spot; anchors.fill: parent; enabled: !face.home; app: face.app; path: "/"; opens: false; z: -1 }
    }
    // ── right: summary ──
    Item {
        visible: face.showHub
        x: face.width - face.margin - face.hubW; y: face.topY; width: face.hubW; height: face.height - y - face.foot
        Head {
            width: parent.width; label: qsTr("Summary").toUpperCase(); z: 5
            info: face.home ? qsTr("One click opens the document; the button on the right of each row shows it in Files. Filter at the top by type or to those you opened today, and on the left by folder. Esc closes.")
                : face.app.sheeted ? qsTr("Arrows: cell · Ctrl+F: search, Enter: next · + − : size · Ctrl+C: copy the cell · F11: full screen · Esc: back")
                : qsTr("PgUp PgDn: page · Ctrl+F: search, Enter: next · + − : size · W: fit to width · P: full page · D: two pages · N: dark paper · A: annotate · O: organize pages · Ctrl+C: copy · F11: full screen · Esc: back")
        }
        Hub { app: face.app; sortName: face.sortName; page: paper.page; y: 34; width: parent.width; height: parent.height - 34 }
    }
    Rectangle {
        visible: face.app.made !== ""
        x: face.middleX - width / 2; y: face.height - 92; z: 6; width: news.implicitWidth + 24; height: 44; color: Theme.nav; border.width: 1; border.color: Theme.creamA(0.2)
        Rectangle { width: 3; height: parent.height; color: Theme.teal }
        Row {
            id: news
            x: 14; height: parent.height; spacing: 10
            Text { anchors.verticalCenter: parent.verticalCenter; width: Math.min(implicitWidth, 280); elide: Text.ElideMiddle; text: Format.baseName(face.app.made); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Medium }
            BarButton { anchors.verticalCenter: parent.verticalCenter; accent: true; label: qsTr("Open").toUpperCase(); onActivated: { const p = face.app.made; face.app.made = ""; face.app.openFile(p); } }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "folder"; tip: qsTr("Show in Files"); onActivated: { face.app.revealPath(face.app.made); face.app.made = ""; } }
        }
    }
    readonly property string now: app.texted ? writer.query : doc.query
    readonly property var found: app.texted ? { n: writer.hits.length, i: writer.hit } : { n: doc.hits.length, i: doc.hit }
    LookTactical { id: quick; app: face.app }
    Show { anchors.fill: parent; app: face.app }
}
