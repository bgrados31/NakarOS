import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Files
import ".."
import "../Menus.js" as Menus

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
    readonly property bool low: height < 560
    readonly property bool showHub: width >= 1100 && height >= 480 && !bare
    readonly property bool showLeft: width >= 760 && height >= 400 && !bare && !app.arranging && (home || app.paged ? home || app.side !== "" : app.sheeted)
    readonly property int margin: width < 480 ? 12 : showLeft ? Math.max(24, Math.round(width * 0.035)) : 20
    readonly property int sideW: Math.round(Math.min(300, Math.max(230, width * 0.19)))
    readonly property int hubW: Math.round(Math.min(300, Math.max(250, width * 0.19)))
    readonly property int topY: bare ? 0 : low ? 48 : 148
    readonly property int cx: bare ? 0 : margin + (showLeft ? sideW + 24 : 0)
    readonly property int cw: width - cx - (bare ? 0 : margin + (showHub ? hubW + 24 : 0))
    readonly property real middleX: cx + cw / 2
    function toastY(h) { return height - h - 34; }
    function focusSearch(t) { if (home) homeFind.start(t); else docFind.start(t); }
    function clearSearch() { homeFind.text = ""; docFind.text = ""; }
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
        title: "DOCUMENTOS"; back: !face.home; canFull: !face.home
        trail: (face.home ? "Recientes" : face.app.fresh ? "Texto nuevo" : Format.baseName(Format.dirName(face.doc.file)) + "  /  " + face.sortName).toUpperCase()
        onBackClicked: face.app.actions.act("home"); onFullClicked: face.app.actions.act("full"); onCloseClicked: face.app.quit()
    }
    readonly property string sortName: ({ pdf: "Documento PDF", word: "Documento de Word", slides: "Presentación", sheet: "Hoja de cálculo", text: "Texto" })[doc.sort] || "Documento"

    // ── document header, like the player row ──
    Item {
        visible: !face.bare && !face.low
        x: face.margin + (face.width >= 760 ? 36 : 0); y: 66; height: 52; width: face.width - x - face.margin
        Rectangle {
            id: badge
            width: 48; height: 48; color: Theme.mix(Theme.nav, Kinds.tint("doc", face.home ? "pdf" : Format.ext(face.doc.file)), 0.45); border.width: 1; border.color: Theme.creamA(0.35)
            Mini { visible: face.app.paged; app: face.app; page: 0; anchors.centerIn: parent; readonly property var z_: face.doc.sizes[0] || [1, 1.4]; height: Math.min(42, 42 * z_[1] / z_[0]); width: height * z_[0] / z_[1] }
            VIcon { visible: face.home; anchors.centerIn: parent; name: "mark"; size: 24; color: Theme.cream }
            Title { visible: !face.home && !face.app.paged; anchors.centerIn: parent; text: (Format.ext(face.doc.file) || "txt").toUpperCase().slice(0, 4); size: 21; color: Theme.cream }
        }
        Column {
            x: 60; anchors.verticalCenter: badge.verticalCenter; width: parent.width - x; spacing: 1
            Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: face.home ? "Tus documentos" : face.app.fresh ? "Texto nuevo" : face.doc.name; color: Theme.white; font.family: Theme.ui; font.pixelSize: 17; font.weight: Font.DemiBold }
            Text {
                width: parent.width; elide: Text.ElideRight; color: face.app.dirty ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium
                text: face.home ? face.app.listing.all.length + " archivos en Descargas, Documentos y Escritorio" : face.app.dirty ? "Sin guardar  ·  Ctrl+S" : face.doc.saving ? "Guardando…" : face.doc.loading ? (face.doc.converting ? "Preparándolo con LibreOffice…" : "Abriendo…") : !face.doc.info ? ""
                    : [face.app.paged ? Format.plural(face.doc.pages, "página", "páginas") : face.app.sheeted ? Format.plural(table.sheets.length, "hoja", "hojas") : "", face.doc.info.size ? Format.human(face.doc.info.size) : ""].filter(x => x).join("  ·  ")
            }
        }
    }

    component Head: Item {
        id: head
        property string label: ""
        property string extra: ""
        property var tabs: []                    // [id, nombre]: tabs instead of the title
        property string tab: ""
        signal picked(string id)
        height: 28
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
        Text { visible: names.width + implicitWidth + 16 < head.width; anchors.right: parent.right; y: 3; text: head.extra; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
        Rectangle { anchors.bottom: parent.bottom; anchors.bottomMargin: 2; width: parent.width; height: 1; color: Theme.creamA(0.14) }
    }

    // ── left: folders, pages, or sheets ──
    Item {
        id: left_
        visible: face.showLeft
        x: face.margin; y: face.topY; width: face.sideW; height: face.height - y - 28
        Head {
            width: parent.width
            label: face.home ? "CARPETAS" : "HOJAS"
            tabs: face.app.paged ? [["pages", "PÁGINAS"], ["index", "ÍNDICE"], ["notes", "NOTAS"]].filter(t => t[0] !== "index" || face.doc.outline.length) : []
            tab: face.app.side; extra: face.app.paged && face.sideW >= 270 ? (paper.page + 1) + " / " + face.doc.pages : ""
            onPicked: id => face.app.prefs.set("side", id)
        }
        Folders { visible: face.home; app: face.app; y: 34; width: parent.width; height: parent.height - 34 }
        PageRows { visible: face.app.paged && face.app.side === "pages"; app: face.app; y: 34; width: parent.width; height: parent.height - 34 }
        Side { visible: face.app.paged && face.app.side !== "pages"; app: face.app; y: 34; width: parent.width; height: parent.height - 34 }
        ListView {
            visible: face.app.sheeted
            y: 34; width: parent.width; height: parent.height - 34; clip: true; spacing: 4; boundsBehavior: Flickable.StopAtBounds
            model: face.app.sheeted ? table.sheets : []
            delegate: Item {
                id: tab
                required property var modelData
                required property int index
                readonly property bool on: index === table.sheet
                readonly property int found: face.doc.hits.reduce((n, h) => n + (h.sheet === index ? 1 : 0), 0)
                width: ListView.view.width; height: 60
                Rectangle { anchors.fill: parent; color: tab.on ? Theme.fade(Theme.teal, 0.2) : Theme.creamA(tabMouse.containsMouse ? 0.12 : 0.07) }
                Rectangle { width: 4; height: parent.height; color: tab.on ? Theme.teal : Theme.creamA(0.12) }
                Column {
                    x: 18; width: parent.width - 30; anchors.verticalCenter: parent.verticalCenter
                    Title { width: parent.width; elide: Text.ElideRight; text: tab.modelData.name.toUpperCase(); size: 25; color: tab.on ? Theme.teal : Theme.cream }
                    Text { text: tab.found ? Format.plural(tab.found, "COINCIDENCIA", "COINCIDENCIAS") : tab.modelData.rows + " FILAS  ·  " + tab.modelData.cols + " COLUMNAS"; color: tab.found ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
                }
                MouseArea { id: tabMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: table.show(tab.index) }
            }
        }
    }

    // ── centro ──
    Head {
        id: midHead
        visible: !face.bare && !face.low
        x: face.cx; y: face.topY; width: face.cw
        label: face.home ? "RECIENTES" : face.app.arranging ? "ORGANIZAR PÁGINAS" : face.app.sheeted ? "HOJA DE CÁLCULO" : face.app.texted ? "TEXTO" : "DOCUMENTO"
        extra: face.home ? Format.plural(face.app.listing.total, "ARCHIVO", "ARCHIVOS") : face.app.arranging ? (board.sel.length ? Format.plural(board.sel.length, "ELEGIDA", "ELEGIDAS") : "ARRASTRA PARA ORDENAR") : face.app.texted ? Format.plural(writer.words, "PALABRA", "PALABRAS") + "  ·  LÍNEA " + writer.row : ""
    }
    readonly property real wellY: topY + (midHead.visible ? 34 : 0)
    Rectangle {
        id: well
        x: face.cx; y: face.wellY; width: face.cw; height: face.height - y - (face.bare ? 0 : 28)
        color: Theme.navA(0.72); border.width: face.bare ? 0 : 1; border.color: Theme.creamA(0.1)
        readonly property int inset: strip.visible ? strip.height : 0

        // bar: search, zoom, and tools
        Item {
            id: strip
            visible: !face.bare && !face.doc.trouble
            width: parent.width; height: 46; z: 4
            readonly property bool roomy: width >= 720
            Rectangle { anchors.fill: parent; anchors.margins: 1; color: Theme.fade(Theme.panel, 0.9) }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.1) }
            component Find: TextField {
                id: box
                function start(t) { input.forceActiveFocus(); if (t) text = t; input.selectAll(); }
                implicitHeight: 30; icon: "search"; anchors.verticalCenter: parent.verticalCenter
            }
            // portada
            Row {
                visible: face.home
                x: 8; height: parent.height; spacing: 8
                Find { id: homeFind; width: Math.min(260, strip.width * 0.4); hint: "Buscar un documento"; onTextChanged: face.app.query = text; onAccepted: face.app.refocus(true); onCancelled: { text = ""; face.app.refocus(); } input.Keys.onDownPressed: face.app.refocus(true) }
                BarButton { anchors.verticalCenter: parent.verticalCenter; drop: true; on: face.app.tab !== "all"; label: face.app.tab === "all" ? (strip.width < 330 ? "TIPOS" : "TODOS LOS TIPOS") : Menus.tabs.find(t => t.id === face.app.tab).label.toUpperCase(); onActivated: from => face.app.menu.openFrom(from, Menus.tabs.map(t => ({ label: t.label, act: "tab:" + t.id, on: t.id === face.app.tab }))) }
            }
            BarButton { visible: face.home; anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; icon: "plus"; label: strip.roomy ? "ABRIR O CREAR" : ""; tip: "Abrir, escribir o unir"; onActivated: from => face.app.menu.openFrom(from, Menus.create(face.app), true) }
            // documento
            Row {
                visible: !face.home && !face.app.arranging && !face.app.marking
                x: 8; height: parent.height; spacing: 6
                Find {
                    id: docFind
                    width: Math.min(230, strip.width * 0.34); hint: "Buscar aquí"
                    onTextChanged: wait.restart()
                    onAccepted: { wait.stop(); if (text !== face.now) face.app.find(text); else face.app.nextHit(1); }
                    onCancelled: { text = ""; wait.stop(); face.app.find(""); face.app.refocus(); }
                    Timer { id: wait; interval: 220; onTriggered: if (docFind.text !== face.now) face.app.find(docFind.text) }
                    Connections { target: face.app; function onModeChanged() { docFind.text = ""; wait.stop(); } }
                }
                Text { visible: docFind.text !== ""; anchors.verticalCenter: parent.verticalCenter; text: face.found.n ? (face.found.i + 1) + " / " + face.found.n : face.doc.searching ? "…" : "NADA"; color: face.found.n ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold }
                BarButton { visible: face.found.n > 1 && strip.roomy; anchors.verticalCenter: parent.verticalCenter; icon: "up"; tip: "Anterior  ·  Mayús+F3"; onActivated: face.app.nextHit(-1) }
                BarButton { visible: face.found.n > 1 && strip.roomy; anchors.verticalCenter: parent.verticalCenter; icon: "chev"; tip: "Siguiente  ·  F3"; onActivated: face.app.nextHit(1) }
            }
            // anotar
            Row {
                id: inks
                visible: face.app.marking && !face.app.arranging
                x: 8; height: parent.height; spacing: strip.roomy ? 3 : 0
                readonly property var tool: face.app.tool
                Repeater { model: Menus.tools; BarButton { required property var modelData; required property int index; visible: strip.roomy || (index < 4 || index > 6) && (strip.width >= 330 || index !== 1 && index !== 2); anchors.verticalCenter: parent.verticalCenter; icon: modelData.icon; on: inks.tool.name === modelData.id; tip: inks.tool.labels[modelData.id] + "  ·  " + (index + 1); onActivated: face.app.actions.act("tool:" + modelData.id) } }
                BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "shapes"; drop: true; on: ["rect", "ellipse", "line", "arrow", "image"].indexOf(inks.tool.name) >= 0; tip: "Formas e imágenes"; onActivated: from => face.app.menu.openFrom(from, Menus.shapes(face.app)) }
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
                BarButton { visible: inks.tool.thick || inks.tool.name === "text"; anchors.verticalCenter: parent.verticalCenter; drop: true; label: inks.tool.name === "text" ? String(inks.tool.size) : inks.tool.width + " PT"; onActivated: from => face.app.menu.openFrom(from, inks.tool.name === "text" ? Menus.letters(face.app) : Menus.widths(face.app)) }
                BarButton { visible: inks.tool.name === "sign"; anchors.verticalCenter: parent.verticalCenter; icon: strip.width >= 820 ? "" : "plus"; label: strip.width >= 820 ? "OTRA FIRMA" : ""; tip: "Otra firma"; onActivated: face.app.actions.act("newSign") }
            }
            // ordenar
            Row {
                visible: face.app.arranging
                x: 8; height: parent.height; spacing: 3
                component Turn: BarButton { property string act: ""; property string name: ""; label: strip.width >= 820 ? name : ""; anchors.verticalCenter: parent ? parent.verticalCenter : undefined; onActivated: face.app.actions.act(act) }
                Turn { visible: strip.width >= 330; enabled: board.sel.length > 0; icon: "undo"; act: "pTurn:-90"; tip: "Girar a la izquierda  ·  Mayús+R" }
                Turn { enabled: board.sel.length > 0; icon: "redo"; act: "pTurn:90"; tip: "Girar a la derecha  ·  R" }
                Turn { enabled: board.sel.length > 0; icon: "copy"; name: "DUPLICAR"; act: "pDouble"; tip: "Duplicar  ·  D" }
                Turn { enabled: board.sel.length > 0; icon: "share"; name: "SACAR A OTRO PDF"; act: "pExtract"; tip: "Sacar a otro PDF  ·  E" }
                Turn { icon: "filePlus"; name: "AÑADIR"; act: "pInsert"; tip: "Añadir páginas  ·  U" }
                Turn { enabled: board.sel.length > 0; icon: "trash"; danger: true; name: "QUITAR"; act: "pDelete"; tip: "Quitar  ·  Supr" }
            }
            Row {
                id: ends
                visible: !face.home
                anchors.right: parent.right; anchors.rightMargin: 8; height: parent.height; spacing: 2
                component Do: BarButton { property string act: ""; anchors.verticalCenter: parent ? parent.verticalCenter : undefined; onActivated: face.app.actions.act(act) }
                readonly property bool plain: !face.app.arranging && !face.app.marking
                Do { visible: parent.plain; icon: "minus"; tip: "Más pequeño"; act: "zoomOut" }
                BarButton { visible: parent.plain && strip.width >= 420; anchors.verticalCenter: parent.verticalCenter; label: (face.app.paged ? paper.percent : face.app.sheeted ? Math.round(table.mag * 100) : Math.round(writer.letter / 15 * 100)) + " %"; tip: face.app.paged ? "Cómo se ve" : ""; onActivated: from => { if (face.app.paged) face.app.menu.openFrom(from, Menus.looks(face.app), true); else face.app.actions.act("zoom:100"); } }
                Do { visible: parent.plain; icon: "plus"; tip: "Más grande"; act: "zoomIn" }
                Do { visible: parent.plain && strip.roomy && face.app.paged; icon: "twoPages"; on: paper.pairs; tip: "Dos páginas  ·  D"; act: "pairs" }
                Do { visible: parent.plain && strip.roomy && face.app.paged; icon: "moon"; on: face.app.night; tip: "Papel oscuro  ·  N"; act: "night" }
                Do { visible: parent.plain && strip.width >= 520 && face.app.paged && face.doc.canEdit; icon: "grid"; tip: "Organizar páginas  ·  O"; act: "arrange" }
                Do { visible: parent.plain && face.app.paged && face.doc.canEdit; icon: "marker"; tip: "Anotar  ·  A"; act: "annotate" }
                Do { visible: parent.plain && face.app.texted && writer.markdown; icon: "eye"; on: writer.preview; tip: "Ver cómo queda"; act: "preview" }
                Do { visible: (face.doc.undoable || (face.app.texted && writer.undoable)) && strip.width >= (parent.plain ? 560 : 900); icon: "undo"; tip: "Deshacer  ·  Ctrl+Z"; act: "undo" }
                Do { visible: face.app.dirty && (parent.plain || strip.width >= 900); accent: true; label: "GUARDAR"; tip: "Ctrl+S"; act: "save" }
                Do { visible: !parent.plain; label: "LISTO"; on: true; tip: "Esc"; act: face.app.arranging ? "arrange" : "annotate" }
                BarButton { visible: parent.plain; anchors.verticalCenter: parent.verticalCenter; icon: "more"; tip: "Más"; onActivated: from => face.app.menu.openFrom(from, Menus.more(face.app), true) }
            }
        }

        Field {
            id: files
            visible: face.home
            anchors.fill: parent; anchors.topMargin: well.inset; anchors.margins: 1
            app: face.app
            pad: 8; centered: false; cardW: Math.max(120, width - 16); cardH: 68; rowGap: 4; titleH: 34; groupGap: 10
            cell: Component { Slot { id: slot; field: files; MatchRow { app: face.app; entry: slot.entry } } }
            heading: Component {
                Text { required property var modelData; visible: modelData.title !== ""; x: modelData.x + 4; y: modelData.y + 8; text: modelData.title.toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1.2 }
            }
        }
        Column {
            visible: face.home && face.app.listing.ready && !face.app.listing.total
            anchors.centerIn: parent; spacing: 6; width: parent.width - 40
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: face.app.query ? "SIN RESULTADOS" : "AÚN NO HAY DOCUMENTOS"; size: 40; color: Theme.creamA(0.7) }
            Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: face.app.query ? "Prueba con otra palabra" : "Lo que guardes en Descargas, Documentos o el Escritorio sale aquí"; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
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
            TextField { id: by; width: Math.min(260, well.width * 0.4); implicitHeight: 30; hint: "Cambiar por…"; onAccepted: writer.swapOne(text); onCancelled: { writer.replacing = false; face.app.refocus(); } }
            BarButton { label: "CAMBIAR"; enabled: writer.hit >= 0; onActivated: writer.swapOne(by.text) }
            BarButton { label: "TODOS"; enabled: writer.hits.length > 0; onActivated: writer.swapAll(by.text) }
            BarButton { icon: "close"; onActivated: { writer.replacing = false; face.app.refocus(); } }
        }
        Column {
            visible: !face.home && (!!face.doc.trouble || (face.doc.loading && late.done))
            anchors.centerIn: parent; spacing: 8; width: parent.width - 40
            Timer { id: late; property bool done: false; interval: 350; running: face.doc.loading; onRunningChanged: if (!running) done = false; onTriggered: done = true }
            Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: (face.doc.trouble ? face.doc.trouble.title : face.doc.converting ? "Preparando el documento" : "Abriendo").toUpperCase(); size: 42; color: Theme.cream }
            Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: face.doc.trouble ? face.doc.trouble.text : face.doc.converting ? "La primera vez tarda unos segundos" : ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
            TextButton { visible: !!face.doc.trouble; anchors.horizontalCenter: parent.horizontalCenter; filled: true; text: face.doc.trouble && face.doc.trouble.code === "password" ? "ESCRIBIR LA CONTRASEÑA" : "VOLVER"; onClicked: face.doc.trouble.code === "password" ? face.app.askPassword() : face.app.goHome() }
        }
        Rectangle { visible: files.dropping || spot.containsDrag; anchors.fill: parent; color: Theme.fade(Theme.teal, 0.08); border.width: 2; border.color: Theme.teal; z: 6 }
        DropSpot { id: spot; anchors.fill: parent; enabled: !face.home; app: face.app; path: "/"; opens: false; z: -1 }
    }
    // ── right: summary ──
    Item {
        visible: face.showHub
        x: face.width - face.margin - face.hubW; y: face.topY; width: face.hubW; height: face.height - y - 28
        Head { width: parent.width; label: "RESUMEN" }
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
            BarButton { anchors.verticalCenter: parent.verticalCenter; accent: true; label: "ABRIR"; onActivated: { const p = face.app.made; face.app.made = ""; face.app.openFile(p); } }
            BarButton { anchors.verticalCenter: parent.verticalCenter; icon: "folder"; tip: "Mostrar en Colección"; onActivated: { face.app.revealPath(face.app.made); face.app.made = ""; } }
        }
    }
    readonly property string now: app.texted ? writer.query : doc.query
    readonly property var found: app.texted ? { n: writer.hits.length, i: writer.hit } : { n: doc.hits.length, i: doc.hit }
    LookTactical { id: quick; app: face.app }
    Show { anchors.fill: parent; app: face.app }
}
