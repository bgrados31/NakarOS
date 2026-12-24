import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Documents face in NakarOS. Start page: in-progress reads in glasses and covers for the rest. With a document open, the page leads:
// location at the top, pages/outline/notes on the left, and a bottom island with context-sensitive controls.
Item {
    id: face
    required property var app
    readonly property var doc: app.doc
    readonly property alias page: files
    readonly property alias paper: paper
    readonly property alias table: table
    readonly property alias writer: writer
    readonly property Item pageList: app.arranging ? board : thumbs
    readonly property alias draw: draw
    readonly property alias quick: quick
    readonly property Item behind: shell.behind
    readonly property bool home: app.mode === "home"
    readonly property bool wide: width >= 900
    readonly property bool slim: width < 620
    readonly property bool sided: app.paged && !app.arranging && app.side !== "" && !app.full && (wide || width >= 700)
    readonly property real middleX: (width + (sided ? isle.width + Theme.rim : 0)) / 2
    function toastY(h) { return height - h - (home ? 26 : 84); }
    function focusSearch(t) { find.start(); if (t) { find.text = t; find.end(); } }
    function clearSearch() { find.text = ""; }

    Shell {
        id: shell
        Field {
            id: files
            anchors.fill: parent; visible: face.home
            app: face.app
            readonly property Columns sets: Columns { width: files.width - 2 * Theme.rim; want: Math.min(176 * face.app.zoom, Math.max(132, (width - Theme.gutter) / 2)) }
            pad: Theme.rim; centered: false; headroom: Theme.under; footroom: face.slim ? 60 + 2 * Theme.rim : Theme.rim
            cardW: sets.w; cardH: Math.round((cardW - 36) * 1.3) + 80; colGap: sets.gap; rowGap: Theme.gutter; titleH: 38; groupGap: 24
            cell: Component { Slot { id: slot; field: files; Cover { app: face.app; entry: slot.entry } } }
            heading: Component {
                SectionHead {
                    required property var modelData
                    visible: modelData.title !== ""
                    x: modelData.x; y: modelData.y; width: files.width - 2 * Theme.rim
                    text: modelData.title; count: modelData.count
                }
            }
            aboveH: reading.height
            above: Reading { id: reading; app: face.app; sets: files.sets }
        }
        Blank {
            visible: face.home && face.app.listing.ready && !face.app.listing.total
            icon: face.app.query ? "search" : face.app.tab === "star" ? "star" : "docs"
            title: face.app.query ? qsTr("Nothing matches \"%1\"").arg(face.app.query) : face.app.tab === "star" ? qsTr("No favorites yet") : qsTr("Nothing here yet")
            text: face.app.query ? qsTr("Search by document name.") : face.app.tab === "star" ? qsTr("Press Ctrl+D on a document to keep it handy here.") : qsTr("Files you save in Documents, Downloads, or Desktop appear here automatically.")
            action: face.app.query || face.app.tab === "star" ? "" : qsTr("Open document")
            onClicked: face.app.actions.act("pick")
        }

        Paper {
            id: paper
            anchors.fill: parent; visible: face.app.paged && !face.app.arranging
            app: face.app
            headroom: face.app.full && !hint.awake ? 12 : Theme.under; footroom: 68 + Theme.rim; leftRoom: face.sided ? isle.width + Theme.rim : 0
            Draw { id: draw; app: face.app; paper: paper }
            SelIsland { app: face.app; paper: paper }
        }
        PageList { id: board; anchors.fill: parent; visible: face.app.paged && face.app.arranging; app: face.app; table: true; headroom: Theme.under; footroom: 68 + Theme.rim; cell: Math.min(210, Math.max(150, width / 6)) }
        Table { id: table; anchors.fill: parent; visible: face.app.sheeted; app: face.app; headroom: Theme.under; footroom: 48 + 2 * Theme.rim }
        Writer { id: writer; anchors.fill: parent; visible: face.app.texted; app: face.app; headroom: Theme.under; footroom: 48 + 2 * Theme.rim }

        // while loading, or on failure
        Column {
            visible: face.app.mode === "open" && face.doc.loading && late.done
            anchors.centerIn: parent; spacing: 14
            Timer { id: late; property bool done: false; interval: 350; running: face.doc.loading; onRunningChanged: if (!running) done = false; onTriggered: done = true }
            Jar { anchors.horizontalCenter: parent.horizontalCenter; width: 84; height: 84; radius: 28; level: 0.5; running: parent.visible; seed: face.doc.name; VIcon { anchors.centerIn: parent; name: "docs"; size: 34; color: Theme.cream } }
            Say { anchors.horizontalCenter: parent.horizontalCenter; title: true; size: 18; text: face.doc.converting ? qsTr("Preparing document") : qsTr("Opening") }
            Say { anchors.horizontalCenter: parent.horizontalCenter; quiet: true; size: 13; text: face.doc.converting ? qsTr("First time takes a few seconds") : face.doc.name }
        }
        Blank {
            visible: face.app.mode === "open" && !!face.doc.trouble
            icon: face.doc.trouble && face.doc.trouble.code === "password" ? "lock" : "docs"
            title: face.doc.trouble ? face.doc.trouble.title : ""; text: face.doc.trouble ? face.doc.trouble.text : ""
            action: face.doc.trouble && face.doc.trouble.code === "password" ? qsTr("Enter password") : qsTr("Back")
            onClicked: face.doc.trouble.code === "password" ? face.app.askPassword() : face.app.goHome()
        }

        islands: [
            TopBar {
                id: top
                win: face.app; behind: shell.behind; showTitle: false
                visible: !face.app.full || hint.awake || face.home
                lead: [
                    RoundButton { visible: !face.home; icon: "back"; tip: qsTr("Back to your documents  ·  Alt+←"); onClicked: face.app.actions.act("home") },
                    Item { visible: face.home; width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "docs"; size: 21; color: Theme.accentText } },
                    Item {
                        visible: !face.home || !face.slim
                        width: names.width + 20; height: 36
                        TextMetrics { id: long; font: title.font; text: title.text }
                        Column {
                            id: names
                            x: 4; anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(Math.max(Math.ceil(long.advanceWidth) + 2, stateLine.text ? 92 : 0), Math.max(60, face.home ? 180 : top.rightStart - (mids.visible ? mids.width + 110 : 100)))
                            Say { id: title; width: parent.width; title: true; elide: Text.ElideMiddle; size: stateLine.visible ? 15 : 18; text: face.home ? qsTr("Documents") : face.app.fresh ? qsTr("New text") : face.doc.name }
                            Say { id: stateLine; visible: text !== ""; width: parent.width; quiet: true; size: 11.5; text: face.home || face.doc.loading ? "" : face.doc.saving ? qsTr("Saving…") : face.app.dirty ? qsTr("Unsaved") : face.app.fresh ? qsTr("Press Ctrl+S to save") : face.doc.info && face.doc.info.office ? qsTr("%1 preview").arg(Format.ext(face.doc.file).toUpperCase()) : face.doc.info ? qsTr("Saved") : "" }
                        }
                    }
                ]
                Item {
                    visible: face.home && !face.slim
                    width: visible ? secs.implicitWidth + 8 : 0; height: 44
                    Glass { anchors.fill: parent; behind: shell.behind }
                    Segments { id: secs; x: 4; y: 4; compact: top.width < 1240; mini: top.width < 900; options: Menus.tabs(); current: face.app.tab; onPicked: id => face.app.actions.act("tab:" + id) }
                }
                Item {
                    id: mids
                    visible: face.app.arranging && !face.slim
                    width: visible ? told.implicitWidth + 36 : 0; height: 44
                    Glass { anchors.fill: parent; behind: shell.behind }
                    Say { id: told; anchors.centerIn: parent; strong: 640; text: board.sel.length ? Format.plural(board.sel.length, qsTr("page selected"), qsTr("pages selected")) : qsTr("Drag pages to reorder them") }
                }
                tools: [
                    SearchPill {
                        id: find
                        visible: !face.app.arranging && (face.home || !!face.doc.info || face.app.fresh)
                        hint: face.home ? qsTr("Search documents") : qsTr("Find in document"); wide: Math.min(260, face.width * 0.36)
                        function end() { Qt.callLater(() => face.app.focusSearch("")); }
                        onTextChanged: wait.restart()
                        onAccepted: { wait.stop(); if (face.home) face.app.refocus(true); else if (text !== face.now) face.app.find(text); else face.app.nextHit(1); }
                        onDone: face.app.refocus()
                        Timer { id: wait; interval: face.home ? 0 : 220; onTriggered: if (face.home || find.text !== face.now) face.app.find(find.text) }
                        Connections { target: face.app; function onModeChanged() { find.text = ""; wait.stop(); } }
                        Keys.onDownPressed: face.home ? face.app.refocus(true) : face.app.nextHit(1)
                        Keys.onUpPressed: if (!face.home) face.app.nextHit(-1)
                    },
                    Say { visible: !face.home && find.text !== "" && find.visible; anchors.verticalCenter: parent.verticalCenter; quiet: !!face.found.n; size: 12.5; rightPadding: 4; text: face.found.n ? (face.doc.searching ? qsTr("%1 of %2+").arg(face.found.i + 1).arg(face.found.n) : qsTr("%1 of %2").arg(face.found.i + 1).arg(face.found.n)) : face.doc.searching ? "…" : qsTr("Nothing") },
                    RoundButton { visible: !face.home && find.text !== "" && face.found.n > 1 && !face.slim; icon: "up"; tip: qsTr("Previous  ·  Shift+F3"); onClicked: face.app.nextHit(-1) },
                    RoundButton { visible: !face.home && find.text !== "" && face.found.n > 1 && !face.slim; icon: "chev"; tip: qsTr("Next  ·  F3"); onClicked: face.app.nextHit(1) },
                    RoundButton { id: add; visible: face.home; icon: "plus"; tip: qsTr("Open, write, or merge"); onClicked: face.app.menu.openFrom(add, Menus.create(face.app), true) },
                    RoundButton { visible: !face.home && face.app.dirty; icon: "undo"; tip: qsTr("Undo  ·  Ctrl+Z"); enabled: face.app.texted ? writer.undoable : face.doc.undoable; onClicked: face.app.actions.act("undo") },
                    RoundButton { visible: !face.home && (face.doc.redoable || (face.app.texted && writer.redoable)) && !face.slim; icon: "redo"; tip: qsTr("Redo  ·  Ctrl+Y"); onClicked: face.app.actions.act("redo") },
                    RoundButton { visible: !face.home && face.app.dirty; filled: true; icon: face.slim ? "save" : ""; label: face.slim ? "" : qsTr("Save"); tip: "Ctrl+S"; onClicked: face.app.actions.act("save") },
                    RoundButton { visible: face.app.paged && !face.app.arranging && face.width >= 700; icon: "sidebar"; on: face.sided; tip: qsTr("Pages, contents, and notes  ·  F9"); onClicked: face.app.actions.act("side:" + (face.app.side || "pages")) },
                    RoundButton { visible: face.app.texted && writer.markdown && !face.slim; icon: "eye"; on: writer.preview; tip: writer.preview ? qsTr("Write") : qsTr("Preview"); onClicked: face.app.actions.act("preview") },
                    RoundButton { id: more; visible: !face.home && !face.app.arranging && !face.doc.trouble; icon: "more"; tip: qsTr("More"); onClicked: face.app.menu.openFrom(more, Menus.more(face.app), true) }
                ]
            },

            // ── sidebar: pages, outline, or notes ──
            Item {
                id: isle
                objectName: "panel"
                visible: x > -width
                x: face.sided ? Theme.rim : -width - 4; y: Theme.under; width: 212; height: face.height - y - Theme.rim
                Behavior on x { NumberAnimation { duration: Theme.plain ? 0 : 220; easing.type: Easing.OutCubic } }
                MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
                Glass { anchors.fill: parent; behind: shell.behind; radius: 26 }
                Segments { id: kinds; x: (parent.width - width) / 2; y: 6; width: implicitWidth; pad: 12; compact: true; mini: false; options: [{ id: "pages", label: qsTr("Pages"), icon: "docs" }, { id: "index", label: qsTr("Outline"), icon: "index" }, { id: "notes", label: qsTr("Notes"), icon: "note" }]; current: face.app.side; onPicked: id => face.app.prefs.set("side", id) }
                PageList { id: thumbs; visible: face.app.side === "pages" && isle.visible; app: face.app; x: 4; y: 48; width: parent.width - 8; height: parent.height - y - 8; cell: 200; footroom: 6 }
                Side { visible: face.app.side !== "pages" && isle.visible; app: face.app; x: 8; y: 52; width: parent.width - 16; height: parent.height - y - 12 }
            },

            // ── abajo: leer ──
            ActionBar {
                id: reads
                behind: shell.behind
                anchors.horizontalCenter: undefined; x: Math.max(Theme.rim, face.middleX - width / 2)
                shown: face.app.paged && !face.app.arranging && !face.app.marking && !face.app.showing && (!face.app.full || hint.awake)
                RoundButton { visible: !face.slim; icon: "back"; tip: qsTr("Previous page  ·  ←"); enabled: paper.row > 0; onClicked: face.app.actions.act("prev") }
                RoundButton { label: qsTr("%1 of %2").arg(paper.page + 1).arg(face.doc.pages); tip: qsTr("Go to page  ·  Ctrl+G"); onClicked: face.app.actions.act("goto") }
                RoundButton { visible: !face.slim; icon: "forward"; tip: qsTr("Next page  ·  →"); enabled: !paper.atEnd; onClicked: face.app.actions.act("next") }
                Line_ { visible: !face.slim }
                RoundButton { icon: "minus"; tip: qsTr("Zoom out  ·  −"); onClicked: face.app.actions.act("zoomOut") }
                RoundButton { id: looks; label: qsTr("%1%").arg(paper.percent); tip: qsTr("View options"); onClicked: face.app.menu.openFrom(looks, Menus.looks(face.app)) }
                RoundButton { icon: "plus"; tip: qsTr("Zoom in  ·  +"); onClicked: face.app.actions.act("zoomIn") }
                Line_ { visible: face.doc.canEdit }
                RoundButton { visible: face.doc.canEdit; icon: "marker"; label: face.width >= 820 ? qsTr("Annotate") : ""; tip: qsTr("Highlight, write, and sign  ·  A"); onClicked: face.app.actions.act("annotate") }
                RoundButton { visible: face.doc.canEdit && !face.slim; icon: "grid"; label: face.width >= 940 ? qsTr("Pages") : ""; tip: qsTr("Reorder, rotate, and remove pages  ·  O"); onClicked: face.app.actions.act("arrange") }
                RoundButton { visible: face.doc.sort === "slides" && !face.slim; filled: true; icon: "play"; label: qsTr("Present"); tip: "F5"; onClicked: face.app.actions.act("show") }
            },
            // ── anotar ──
            ActionBar {
                id: marks
                behind: shell.behind
                anchors.horizontalCenter: undefined; x: Math.max(Theme.rim, face.middleX - width / 2)
                shown: face.app.marking && !face.app.arranging && face.app.paged
                readonly property var tool: face.app.tool
                Repeater { model: Menus.tools; RoundButton { required property var modelData; required property int index; visible: face.width >= 560 || index < 4 || index > 6; icon: modelData.icon; on: marks.tool.name === modelData.id; ink: on && marks.tool.colored ? Theme.mix(marks.tool.colorOf(modelData.id), Theme.cream, marks.tool.colorOf(modelData.id) === "#1c1c1f" ? 0.8 : 0.1) : on ? Theme.accentText : Theme.cream; tip: marks.tool.labels[modelData.id] + "  ·  " + (index + 1); onClicked: face.app.actions.act("tool:" + modelData.id) } }
                RoundButton { id: forms; readonly property bool one: ["rect", "ellipse", "line", "arrow", "image"].indexOf(marks.tool.name) >= 0; icon: "shapes"; on: one; tip: one ? marks.tool.labels[marks.tool.name] : qsTr("Shapes and images"); onClicked: face.app.menu.openFrom(forms, Menus.shapes(face.app)) }
                Line_ { visible: marks.tool.colored }
                Repeater {
                    model: marks.tool.colored && face.width >= 760 ? marks.tool.colors : []
                    Item {
                        required property string modelData
                        width: 26; height: 36
                        Rectangle { anchors.centerIn: parent; width: marks.tool.color === parent.modelData ? 24 : dot.containsMouse ? 21 : 17; height: width; radius: width / 2; color: parent.modelData; border.width: marks.tool.color === parent.modelData ? 3 : 1; border.color: marks.tool.color === parent.modelData ? Theme.panel : Theme.creamA(0.25); Rectangle { visible: marks.tool.color === parent.parent.modelData; anchors.fill: parent; anchors.margins: -2; radius: width / 2; color: "transparent"; border.width: 2; border.color: Theme.cream } }
                        MouseArea { id: dot; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.actions.act("color:" + parent.modelData) }
                    }
                }
                RoundButton { id: size; visible: marks.tool.thick || marks.tool.name === "text"; label: marks.tool.name === "text" ? qsTr("Font %1").arg(marks.tool.size) : qsTr("%1 pt").arg(marks.tool.width); tip: marks.tool.name === "text" ? qsTr("Font size") : qsTr("Thickness"); onClicked: face.app.menu.openFrom(size, marks.tool.name === "text" ? Menus.letters(face.app) : Menus.widths(face.app)) }
                RoundButton { visible: marks.tool.name === "sign"; label: qsTr("New signature"); onClicked: face.app.actions.act("newSign") }
                Line_ {}
                RoundButton { soft: true; label: qsTr("Done"); tip: "Esc"; onClicked: face.app.toggleMarking() } // untranslated
            },
            // ── ordenar ──
            ActionBar {
                behind: shell.behind
                shown: face.app.arranging
                readonly property bool some: board.sel.length > 0
                readonly property bool words: face.width >= 1000
                id: sorts
                component Do: RoundButton { property string name: ""; property string act: ""; property string keys: ""; label: sorts.words ? name : ""; tip: (sorts.words ? "" : name) + (keys ? (sorts.words ? "" : "  ·  ") + keys : ""); onClicked: face.app.actions.act(act) }
                Do { visible: face.width >= 360; enabled: sorts.some; icon: "undo"; act: "pTurn:-90"; tip: qsTr("Rotate left  ·  Shift+R") }
                Do { enabled: sorts.some; icon: "redo"; act: "pTurn:90"; tip: qsTr("Rotate right  ·  R") }
                Do { enabled: sorts.some; icon: "copy"; name: qsTr("Duplicate"); act: "pDouble"; keys: "D" }
                Do { enabled: sorts.some; icon: "share"; name: qsTr("Extract to new PDF"); act: "pExtract"; keys: "E" }
                Do { icon: "filePlus"; name: qsTr("Add"); act: "pInsert"; keys: "U" }
                Do { enabled: sorts.some; icon: "trash"; danger: true; name: qsTr("Remove"); act: "pDelete"; keys: qsTr("Del") }
                Line_ {}
                RoundButton { soft: true; label: qsTr("Done"); tip: "Esc"; onClicked: face.app.toggleArranging() } // untranslated
            },
            // ── sheets ──
            ActionBar {
                id: leaves
                behind: shell.behind
                shown: face.app.sheeted
                Say { anchors.verticalCenter: parent.verticalCenter; leftPadding: 12; rightPadding: 6; strong: 680; text: table.place }
                Say { visible: text !== "" && (face.width >= 360 || table.sheets.length < 2); anchors.verticalCenter: parent.verticalCenter; rightPadding: 8; quiet: true; size: 13; width: Math.min(implicitWidth, face.width * 0.34); text: table.several ? table.statText : table.cur ? table.cur.formula ? "=" + table.cur.formula : table.textOf(table.cur) : "" }
                Line_ {}
                Flickable {
                    visible: table.sheets.length > 1
                    height: parent.height; width: Math.min(tabs_.implicitWidth, face.width * (face.width < 360 ? 0.6 : 0.42)); contentWidth: tabs_.implicitWidth; clip: true; boundsBehavior: Flickable.StopAtBounds
                    Segments { id: tabs_; height: parent.height; options: table.sheets.map((s, i) => ({ id: String(i), label: s.name })); current: String(table.sheet); onPicked: id => table.show(+id) }
                }
                RoundButton { visible: !face.slim; icon: "minus"; tip: qsTr("Zoom out"); onClicked: face.app.actions.act("zoomOut") }
                Say { visible: !face.slim; anchors.verticalCenter: parent.verticalCenter; size: 13; text: qsTr("%1%").arg(Math.round(table.mag * 100)) }
                RoundButton { visible: !face.slim; icon: "plus"; tip: qsTr("Zoom in"); onClicked: face.app.actions.act("zoomIn") }
            },
            // ── textos ──
            ActionBar {
                behind: shell.behind
                shown: face.app.texted
                Row {
                    visible: writer.replacing; spacing: 6; height: parent.height
                    TextField { id: by; width: Math.min(220, face.width * 0.3); implicitHeight: 34; anchors.verticalCenter: parent.verticalCenter; hint: qsTr("Replace with…"); onAccepted: writer.swapOne(text); onCancelled: { writer.replacing = false; face.app.refocus(); } }
                    RoundButton { label: qsTr("Replace"); enabled: writer.hit >= 0; onClicked: writer.swapOne(by.text) }
                    RoundButton { label: qsTr("All"); enabled: writer.hits.length > 0; onClicked: writer.swapAll(by.text) }
                    RoundButton { icon: "close"; tip: qsTr("Close"); onClicked: { writer.replacing = false; face.app.refocus(); } }
                }
                Say { visible: !writer.replacing; anchors.verticalCenter: parent.verticalCenter; leftPadding: 12; strong: 620; text: Format.plural(writer.words, qsTr("word"), qsTr("words")) }
                Say { visible: !writer.replacing && !face.slim; anchors.verticalCenter: parent.verticalCenter; leftPadding: 10; rightPadding: 8; quiet: true; size: 13; text: [qsTr("Line %1, column %2").arg(writer.row).arg(writer.col), face.doc.info && face.doc.info.encoding && !/utf-?8/i.test(face.doc.info.encoding) ? face.doc.info.encoding : "", writer.locked ? qsTr("Read-only") : ""].filter(x => x).join("  ·  ") }
                Line_ { visible: !writer.replacing }
                RoundButton { visible: !writer.replacing; icon: "minus"; tip: qsTr("Smaller text"); onClicked: face.app.actions.act("zoomOut") }
                RoundButton { visible: !writer.replacing; icon: "plus"; tip: qsTr("Larger text"); onClicked: face.app.actions.act("zoomIn") }
                RoundButton { visible: !writer.replacing && !writer.locked && !face.slim; icon: "refresh"; tip: qsTr("Find and replace  ·  Ctrl+H"); onClicked: face.app.actions.act("replace") }
            },
            // in a narrow window, start-page sections wrap down
            ActionBar {
                behind: shell.behind
                shown: face.home && face.slim && face.height >= 420 && !face.app.quick.shown
                Segments { height: parent.height; compact: true; mini: face.width < 420; options: Menus.tabs(); current: face.app.tab; onPicked: id => face.app.actions.act("tab:" + id) }
            },
            // newly created file: open it
            ActionBar {
                behind: shell.behind; rise: 60 + Theme.rim
                shown: face.app.made !== ""
                Say { anchors.verticalCenter: parent.verticalCenter; leftPadding: 12; rightPadding: 8; width: Math.min(implicitWidth, face.width * 0.5); elide: Text.ElideMiddle; text: Format.baseName(face.app.made) }
                RoundButton { filled: true; label: qsTr("Open"); onClicked: { const p = face.app.made; face.app.made = ""; face.app.openFile(p); } }
                RoundButton { icon: "folder"; tip: qsTr("Show in folder"); onClicked: { face.app.revealPath(face.app.made); face.app.made = ""; } }
            },
            LookNacre { id: quick; app: face.app; z: 70 },
            Show { anchors.fill: parent; app: face.app },
            Rectangle { visible: files.dropping || spot.containsDrag; x: Theme.rim; y: Theme.under; width: parent.width - 2 * Theme.rim; height: parent.height - y - Theme.rim; radius: 26; color: Theme.fade(Theme.red, 0.05); border.width: 2; border.color: Theme.fade(Theme.red, 0.55) }
        ]
    }
    component Line_: Rectangle { width: 1; height: 20; anchors.verticalCenter: parent ? parent.verticalCenter : undefined; color: Theme.creamA(0.14) }
    readonly property string now: app.texted ? writer.query : doc.query
    readonly property var found: app.texted ? { n: writer.hits.length, i: writer.hit } : { n: doc.hits.length, i: doc.hit }
    DropSpot { id: spot; anchors.fill: parent; enabled: !face.home; app: face.app; path: "/"; opens: false; z: -1 }
    // in fullscreen the islands tuck away and reappear on hover
    HoverHandler { id: hint; property bool awake: true; onPointChanged: if (face.app.full) { const y = point.position.y; awake = y < 90 || y > face.height - 110; } }
    Connections { target: face.app; function onFullChanged() { hint.awake = !face.app.full; } }
}
