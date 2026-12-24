import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus
import "../Detail.js" as Detail

// Packages face in NakarOS: archive contents with its jar above, and a bottom island showing where it extracts.
// When creating one, options live in a right-hand sheet, or overlay in a narrow window.
Item {
    id: face
    required property var app
    readonly property alias page: files
    readonly property alias quick: quick
    readonly property Item behind: shell.behind
    readonly property alias sheet: options
    readonly property real middleX: files.width / 2
    function toastY(h) { return height - h - (isle.shown || bar.shown ? 82 : 22); }
    function focusSearch(t) { find.start(); if (t) find.text = t; }

    readonly property bool wide: width >= 860
    readonly property bool making: app.making
    property bool optionsOpen: false                 // requested on demand in a narrow window
    readonly property bool optioned: making && (app.converting || app.make.items.length > 0) && (wide || optionsOpen || app.converting)
    readonly property bool detailed: !making && app.mode === "open" && !!app.pack.info && app.width >= 1040 && app.detailed
    readonly property bool slim: width < 620

    Shell {
        id: shell
        FilesNacre {
            id: files
            app: face.app; mode: face.app.viewMode
            width: parent.width - (face.optioned && face.wide ? options.width + Theme.rim : face.detailed ? sheet_.width + Theme.rim : 0); height: parent.height
            headroom: Theme.under; footroom: 76 + Theme.rim
            aboveH: head.height
            above: Head { id: head; app: face.app }
        }
        Rectangle { visible: files.dropping; x: Theme.rim; y: Theme.under; width: files.width - 2 * Theme.rim; height: parent.height - y - Theme.rim; radius: 26; color: Theme.fade(Theme.red, 0.05); border.width: 2; border.color: Theme.fade(Theme.red, 0.55) }
        Blank {
            anchors.centerIn: undefined
            x: (files.width - width) / 2; y: Math.max(files.headroom + 10, (files.height - height) / 2)
            visible: face.app.listing.ready ? !face.app.listing.total && face.app.mode !== "home" : face.app.pack.loading && slow.running === false
            icon: face.app.pack.trouble && face.app.mode === "open" ? (face.app.pack.errorCode === "password" ? "lock" : "archive") : face.app.query ? "search" : "archive"
            title: Theme.phrase(face.app.emptyText[0]); text: face.app.emptyText[1]
            action: face.app.mode === "make" ? qsTr("Choose files") : face.app.mode === "open" && face.app.pack.trouble ? (face.app.pack.errorCode === "password" ? qsTr("Enter password") : qsTr("Open another")) : ""
            onClicked: face.app.mode === "make" ? face.app.actions.act("newPack") : face.app.pack.errorCode === "password" ? face.app.pack.load() : face.app.actions.act("openPack")
            Timer { id: slow; interval: 300; running: face.app.pack.loading }
        }
        islands: [
            TopBar {
                id: top
                win: face.app; behind: shell.behind; showTitle: false
                lead: [
                    RoundButton { visible: face.app.mode !== "home"; icon: "back"; tip: face.app.canUp || face.app.query ? qsTr("Up  ·  Backspace") : qsTr("Back to start"); onClicked: face.app.actions.act("back") },
                    Item { visible: face.app.mode === "home"; width: 40; height: 36; VIcon { anchors.centerIn: parent; name: "archive"; size: 21; color: Theme.accentText } },
                    Route { app: face.app; editable: false; room: Math.max(80, top.rightStart - 2 * Theme.rim - 64) }
                ]
                tools: [
                    SearchPill {
                        id: find
                        visible: face.app.mode === "open" && !!face.app.pack.info
                        hint: qsTr("Search entire archive"); wide: Math.min(260, face.width * 0.4)
                        onTextChanged: face.app.query = text
                        onAccepted: face.app.refocus(true); onDone: face.app.refocus()
                        Connections { target: face.app; function onQueryChanged() { if (find.text !== face.app.query) find.text = face.app.query; } }
                        Keys.onDownPressed: face.app.refocus(true)
                    },
                    RoundButton { id: put; visible: !face.slim && (face.app.mode === "make" || (face.app.mode === "open" && face.app.pack.canEdit)); icon: "plus"; tip: qsTr("Add"); onClicked: face.app.menu.openFrom(put, face.app.mode === "make" ? Menus.source(face.app) : Menus.create(face.app), true) },
                    RoundButton { id: looks; visible: (face.app.mode === "make" || !!face.app.pack.info) && !face.slim; icon: face.app.viewMode === "list" ? "list" : "grid"; tip: qsTr("View and sort"); onClicked: face.app.menu.openFrom(looks, Menus.looks(face.app), true) },
                    RoundButton { visible: !!face.app.pack.info && face.app.mode === "open" && face.app.width >= 1040 && !face.making; icon: "info"; on: face.detailed; tip: qsTr("Details  ·  Ctrl+Shift+I"); onClicked: face.app.actions.act("details") },
                    RoundButton { id: more; visible: face.app.mode === "open" || face.slim; icon: "more"; tip: qsTr("More"); onClicked: face.app.menu.openFrom(more, face.slim ? face.app.folderMenu() : Menus.more(face.app), true) }
                ]
            },
            ListHead { app: face.app; files: files; behind: shell.behind },
            // ── destination and action ──
            ActionBar {
                id: bar
                z: options.visible && !face.wide ? 62 : 45
                readonly property bool some: face.app.sel.count > 0
                readonly property bool open: face.app.mode === "open" && !face.app.converting
                readonly property bool words: files.width >= 820
                shown: !isle.shown && !face.app.quick.shown && (face.making ? face.app.make.ready : face.app.mode === "open" && !!face.app.pack.info)
                behind: shell.behind
                anchors.horizontalCenter: undefined; x: Math.max(Theme.rim, face.middleX - width / 2)
                component Do: RoundButton { property string name: ""; property string act: ""; property string keys: ""; tip: name + (keys ? "  ·  " + keys : ""); onClicked: face.app.actions.act(act) }
                RoundButton { visible: bar.some; icon: "close"; tip: qsTr("Clear selection  ·  Esc"); onClicked: face.app.sel.clear() }
                Say { visible: bar.some && files.width >= 400; anchors.verticalCenter: parent.verticalCenter; strong: 640; rightPadding: 8; text: Format.plural(face.app.sel.count, qsTr("selected"), qsTr("selected", "plural")) }
                Do { visible: bar.some && bar.open && files.width >= 560; icon: "eye"; name: qsTr("Quick look"); act: "look"; keys: qsTr("Space") }
                Do { visible: bar.some && bar.open; icon: "copy"; name: qsTr("Copy"); act: "copy"; keys: "Ctrl+C" }
                Do { visible: face.app.sel.count === 1 && bar.open && face.app.pack.canEdit; icon: "rename"; name: qsTr("Rename"); act: "rename"; keys: "F2" }
                Do { visible: bar.some && (face.app.mode === "make" || face.app.pack.canEdit) && !face.app.converting; icon: face.app.mode === "make" ? "minus" : "trash"; danger: true; name: face.app.mode === "make" ? qsTr("Remove from playlist") : qsTr("Remove from archive"); act: "remove"; keys: qsTr("Del") }
                Rectangle { visible: bar.some; width: 1; height: 20; anchors.verticalCenter: parent.verticalCenter; color: Theme.creamA(0.14) }
                RoundButton {
                    id: where
                    readonly property string p: face.making ? face.app.make.folder : face.app.target
                    icon: "folder"; iconSize: 19; label: files.width >= 480 ? (p === face.app.homeDir ? qsTr("Home folder") : face.app.places.label(p)) : ""; tip: qsTr("Goes to %1").arg(Format.pretty(p, face.app.homeDir))
                    onClicked: face.app.menu.openFrom(where, face.making ? Menus.makeIn(face.app) : Menus.dest(face.app))
                }
                RoundButton { id: how; visible: bar.open && (!bar.some || files.width >= 360); icon: "sliders"; tip: qsTr("When extracting"); onClicked: face.app.menu.openFrom(how, Menus.how(face.app), true) }
                RoundButton { visible: face.making && !face.wide && !face.app.converting; icon: "sliders"; label: files.width >= 480 ? qsTr("Options") : ""; tip: qsTr("Format, password, and more"); onClicked: face.optionsOpen = true }
                RoundButton {
                    filled: true; icon: face.making ? "archive" : "download"; iconSize: 18
                    label: face.app.converting ? qsTr("Save") : face.making ? (face.app.make.several ? qsTr("Create %1 archives").arg(face.app.make.items.length) : qsTr("Compress")) : bar.some ? qsTr("Extract") : qsTr("Extract all")
                    tip: face.making ? qsTr("Ctrl+Enter") : "Ctrl+E"
                    onClicked: face.making ? face.app.actions.act("create") : face.app.actions.act("extract")
                }
            },
            JobIsland { id: isle; visible: shown && !face.app.quick.shown; app: face.app; behind: shell.behind; x: Math.max(Theme.rim, face.middleX - width / 2); y: face.height - height - Theme.rim; z: 46 },
            InfoSheet { id: sheet_; visible: face.detailed; app: face.app; d: Detail.build(face.app); behind: shell.behind; x: face.width - width - Theme.rim; y: Theme.under; width: 292; height: face.height - y - Theme.rim },
            Rectangle { visible: options.visible && !face.wide; anchors.fill: parent; z: 60; color: Theme.dark ? Qt.rgba(0, 0, 0, 0.55) : Qt.rgba(0, 0.08, 0.1, 0.35); MouseArea { anchors.fill: parent; onClicked: options.closed() } },
            Options {
                id: options
                visible: face.optioned && !isle.working
                app: face.app; behind: shell.behind; z: face.wide ? 40 : 61
                closable: !face.wide || face.app.converting
                onClosed: { face.optionsOpen = false; if (face.app.converting) face.app.converting = false; face.app.refocus(); }
                width: Math.min(342, face.width - 2 * Theme.rim); x: face.width - width - Theme.rim; y: face.wide ? Theme.under : Theme.rim; height: face.height - y - (face.wide ? Theme.rim : 48 + 2 * Theme.rim)
            },
            LookNacre { id: quick; app: face.app; z: 70 }
        ]
    }
    Connections { target: face.app; function onModeChanged() { face.optionsOpen = false; } }
}
