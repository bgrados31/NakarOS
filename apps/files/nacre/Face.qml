import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus
import "../Detail.js" as Detail

// Collection face in NakarOS: a start page with your places and drives, large icons, list or columns, and everything
// else in islands: places panel, path bar, tools, detail card, and selection actions at the bottom.
Item {
    id: face
    required property var app
    readonly property alias page: files.field
    readonly property alias quick: quick
    readonly property alias files: files
    readonly property alias sheet: sheet
    readonly property Item behind: shell.behind
    readonly property bool editing: path.editing
    readonly property real middleX: main.x + files.width / 2
    readonly property point corner: Qt.point(main.x + files.width - Theme.rim, height - (dock ? 66 + Theme.rim : Theme.rim))
    readonly property bool dock: chosen.shown || tray.shown || pick.visible       // a bottom island is visible
    function toastY(h) { return height - h - (dock ? 78 : 22); }
    function focusSearch(t) { find.start(); if (t) find.text = t; }
    function editPath() { path.edit(); }
    function openSort() { app.menu.openFrom(looks, app.sortMenu(), true); }

    readonly property bool pinned: app.navShown && !app.drawer
    readonly property bool tabbed: app.tabs.length > 1 && !app.picker.active
    readonly property bool detailed: app.width >= 1080 && app.prefs.get("details") && !app.picker.active && !app.inStart
    readonly property bool slim: main.width < 620

    Shell {
        id: shell
        Item {
            id: main
            x: face.pinned ? Theme.rim + places.width : 0; width: parent.width - x; height: parent.height
            Files {
                id: files
                app: face.app
                width: parent.width - (face.detailed ? sheet.width + Theme.rim : 0); height: parent.height
                headroom: Theme.under + (face.tabbed ? 52 : 0); footroom: 76 + Theme.rim
            }
        }
        islands: [
            Item {
                x: main.x; width: main.width; height: Theme.under; z: 50
                TopBar {
                    id: bar
                    win: face.app; behind: shell.behind; showTitle: false
                    lead: [
                        RoundButton { visible: !face.pinned || face.app.drawer; icon: "sidebar"; on: face.app.navShown; tip: qsTr("Places  ·  F9"); onClicked: face.app.toggleNav() },
                        RoundButton { icon: "back"; tip: qsTr("Back  ·  Alt+←"); enabled: face.app.pos > 0; onClicked: face.app.actions.act("back") },
                        RoundButton { visible: !face.slim; icon: "forward"; tip: qsTr("Forward  ·  Alt+→"); enabled: face.app.pos < face.app.hist.length - 1; onClicked: face.app.actions.act("forward") },
                        Route { id: path; app: face.app; room: Math.max(60, bar.rightStart - 2 * Theme.rim - 24 - (face.slim ? 38 : 76) - (!face.pinned || face.app.drawer ? 38 : 0)) }
                    ]
                    tools: [
                        SearchPill {
                            id: find
                            hint: face.app.inVirtual || face.app.inTrash ? qsTr("Search here") : qsTr("Search here and subfolders"); wide: Math.min(250, main.width * 0.36)
                            onTextChanged: face.app.query = text
                            onAccepted: face.app.refocus(true); onDone: face.app.refocus()
                            Connections { target: face.app; function onQueryChanged() { if (find.text !== face.app.query) find.text = face.app.query; } }
                            Keys.onDownPressed: face.app.refocus(true)
                        },
                        RoundButton { visible: face.app.writable && !face.slim; id: make; icon: "plus"; tip: qsTr("New"); onClicked: { face.app.actions.loadTemplates(); face.app.menu.openFrom(make, Menus.create(face.app), true); } },
                        RoundButton { visible: face.app.inTrash && face.app.listing.total > 0; icon: "trash"; danger: true; label: face.slim ? "" : qsTr("Empty"); tip: face.slim ? qsTr("Empty Trash") : ""; onClicked: face.app.actions.act("empty") },
                        RoundButton { id: looks; visible: !face.app.inStart && bar.width >= 420; icon: face.app.viewMode === "list" ? "list" : face.app.viewMode === "columns" ? "columns" : "grid"; tip: qsTr("View and sort  ·  Ctrl+Shift+L"); onClicked: face.app.menu.openFrom(looks, Menus.looks(face.app), true) },
                        RoundButton { visible: main.width >= 760 && face.app.width >= 1080 && !face.app.inStart; icon: "info"; on: face.detailed; tip: qsTr("Details  ·  Ctrl+Shift+I"); onClicked: face.app.actions.act("details") },
                        RoundButton { id: more; icon: "more"; tip: qsTr("More"); onClicked: face.app.menu.openFrom(more, face.slim ? Menus.all(face.app) : Menus.more(face.app), true) }
                    ]
                }
            },
            TabStrip {
                visible: face.tabbed; behind: shell.behind
                x: main.x + Theme.rim; y: Theme.under; width: files.width - 2 * Theme.rim
                items: face.app.tabItems; current: face.app.cur
                accepts: (urls, i) => face.app.drops.can(urls, i === face.app.cur ? face.app.dir : face.app.tabs[i].dir)
                onPicked: i => face.app.selectTab(i)
                onClosed: i => face.app.closeTab(i)
                onAdded: face.app.newTab(face.app.startDir)
                onDropped: (ev, i) => face.app.drops.take(ev, i === face.app.cur ? face.app.dir : face.app.tabs[i].dir)
            },
            ListHead { app: face.app; files: files.field; behind: shell.behind; originX: main.x },
            // what is being searched and where
            ActionBar {
                visible: face.app.query !== "" && opacity > 0; shown: face.app.query !== "" && !face.app.sel.count && !pick.visible; behind: shell.behind
                anchors.horizontalCenter: undefined; x: face.middleX - width / 2
                RoundButton { id: kind; readonly property string cur: face.app.listing.findKind; on: cur !== ""; icon: "filters"; label: Theme.phrase(Menus.labelOf(Menus.kinds(), cur)); onClicked: face.app.menu.openFrom(kind, Menus.choice(Menus.kinds(), "findKind", cur)) }
                RoundButton { id: when; readonly property string cur: face.app.listing.findDate; on: cur !== ""; icon: "calendar"; label: Theme.phrase(Menus.labelOf(Menus.dates(), cur)); onClicked: face.app.menu.openFrom(when, Menus.choice(Menus.dates(), "findDate", cur)) }
                Say { anchors.verticalCenter: parent.verticalCenter; quiet: true; leftPadding: 6; rightPadding: 12; text: face.app.listing.searching ? qsTr("Searching…") : Format.plural(face.app.listing.total, qsTr("result"), qsTr("results")) }
            },
            // copied items wait here until dropped into a folder
            ActionBar {
                id: tray
                shown: face.app.canPaste && !face.app.sel.count && face.app.query === "" && !pick.visible; behind: shell.behind
                anchors.horizontalCenter: undefined; x: face.middleX - width / 2
                Item { width: 36; height: 36; VIcon { anchors.centerIn: parent; name: face.app.clip.mode === "cut" ? "cut" : "copy"; size: 19; color: Theme.accentText } }
                Say { anchors.verticalCenter: parent.verticalCenter; rightPadding: 10; strong: 600; text: face.app.clip.mode === "cut" ? Format.plural(face.app.clip.paths.length, qsTr("1 item to move"), qsTr("%1 items to move")) : Format.plural(face.app.clip.paths.length, qsTr("item copied"), qsTr("items copied")) }
                RoundButton { filled: true; label: face.app.clip.mode === "cut" ? qsTr("Move here") : qsTr("Paste here"); tip: "Ctrl+V"; onClicked: face.app.actions.act("paste") }
                RoundButton { icon: "close"; tip: qsTr("Forget it"); onClicked: face.app.clip.clear() }
            },
            ActionBar {
                id: chosen
                readonly property bool bin: face.app.inTrash
                readonly property bool stars: face.app.sel.count > 0 && face.app.sel.entries.every(e => face.app.isStarred(e.path))
                readonly property bool words: files.width >= 760
                shown: face.app.sel.count > 0 && !pick.visible && !face.app.quick.shown; behind: shell.behind
                anchors.horizontalCenter: undefined; x: Math.max(Theme.rim, face.middleX - width / 2)
                component Do: RoundButton { property string name: ""; property string act: ""; property string keys: ""; label: chosen.words ? name : ""; tip: chosen.words ? keys : name + (keys ? "  ·  " + keys : ""); onClicked: face.app.actions.act(act) }
                RoundButton { icon: "close"; tip: qsTr("Clear selection  ·  Esc"); onClicked: face.app.sel.clear() }
                Say { anchors.verticalCenter: parent.verticalCenter; strong: 640; rightPadding: 10; text: Format.plural(face.app.sel.count, qsTr("selected"), qsTr("selected", "plural")) }
                Do { visible: !chosen.bin; icon: "copy"; name: qsTr("Copy"); act: "copy"; keys: "Ctrl+C" }
                Do { visible: !chosen.bin; icon: "cut"; name: qsTr("Move"); act: "cut"; keys: "Ctrl+X" }
                Do { visible: !chosen.bin; icon: "rename"; name: qsTr("Name"); act: "rename"; keys: "F2" }
                Do { visible: !chosen.bin; icon: chosen.stars ? "star" : "starLine"; on: chosen.stars; name: qsTr("Star"); act: "star" }
                Do { visible: !chosen.bin; icon: "trash"; danger: true; name: qsTr("Trash"); act: "trash"; keys: qsTr("Del") }
                Do { visible: chosen.bin; icon: "restore"; name: qsTr("Restore"); act: "restore" }
                Do { visible: chosen.bin; icon: "trash"; danger: true; name: qsTr("Delete"); act: "deltrash"; keys: qsTr("Del") }
                RoundButton { id: rest; icon: "more"; tip: qsTr("More"); onClicked: face.app.menu.openFrom(rest, face.app.itemMenu(), true) }
            },
            InfoSheet { id: sheet; visible: face.detailed; app: face.app; d: Detail.build(face.app); behind: shell.behind; x: face.width - width - Theme.rim; y: Theme.under; width: 292; height: face.height - y - Theme.rim },
            PickIsland { id: pick; app: face.app; behind: shell.behind; x: main.x + Theme.rim; width: main.width - 2 * Theme.rim; y: face.height - height - Theme.rim; z: 46 },
            Rectangle { visible: face.app.drawer && face.app.open; anchors.fill: parent; z: 60; color: Theme.dark ? Qt.rgba(0, 0, 0, 0.55) : Qt.rgba(0, 0.08, 0.1, 0.35); MouseArea { anchors.fill: parent; onClicked: face.app.open = false } },
            Sidebar {
                id: places
                visible: face.app.navShown
                app: face.app; behind: shell.behind; z: 61
                x: Theme.rim; y: Theme.rim; width: Math.min(232, face.width - 2 * Theme.rim); height: face.height - 2 * Theme.rim
            },
            LookNacre { id: quick; app: face.app; z: 70 }
        ]
    }
}
