import QtQuick
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// Sidebar (F9): standard places, favorites, drives with free space, and folder tree, which
// auto-expands to the current folder. Drag its right edge to resize.
Rectangle {
    id: nav
    required property var app
    property bool railed: false          // the drives are already on the right edge
    readonly property var places: app.places
    color: Theme.navA(app.drawer ? 0.97 : 0.55)
    clip: true
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }

    // ── folder tree ──
    property var kids: ({})        // path -> subfolders, loaded on expand
    property var open: ({})
    property var asking: ({})
    readonly property var roots: [{ name: qsTr("Home"), path: app.homeDir, kids: true }, { name: qsTr("Computer"), path: "/", kids: true }]
        .concat(app.drives.list.filter(d => d.mounted && d.eject).map(d => ({ name: d.label, path: d.path, icon: d.icon, kids: true })))
    function load(path) {
        if (asking[path]) return;
        asking[path] = true;
        app.engine.run(["subdirs", path, app.showHidden ? "1" : "0"], r => {
            delete asking[path];
            if (JSON.stringify(kids[path]) === JSON.stringify(r.dirs || [])) return;
            const k = Object.assign({}, kids); k[path] = r.dirs || []; kids = k;
        });
    }
    function setOpen(path, on) {
        const o = Object.assign({}, open);
        if (on) { o[path] = true; if (!kids[path]) load(path); } else delete o[path];
        open = o;
    }
    readonly property var nodes: {
        const out = [], title = n => places.byPath[n.path] && n.path !== "/" ? places.label(n.path) : n.name;
        const walk = (n, depth) => {
            out.push({ name: title(n), path: n.path, icon: n.icon || places.icon(n.path), kids: n.kids, depth: depth });
            if (open[n.path] && kids[n.path])
                kids[n.path].map(c => ({ c: c, key: Format.naturalKey(title(c)) })).sort((a, b) => Format.natural(a.key, b.key)).forEach(x => walk(x.c, depth + 1));
        };
        roots.forEach(r => walk(r, 0));
        return out;
    }
    function reveal() {
        const dir = app.dir;
        let root = null;
        roots.forEach(r => { if ((dir === r.path || dir.startsWith(r.path === "/" ? "/" : r.path + "/")) && (!root || r.path.length > root.path.length)) root = r; });
        if (!root || dir === root.path) return;
        const o = Object.assign({}, open);
        let p = root.path;
        const add = () => { o[p] = true; if (!kids[p]) load(p); };
        add();
        dir.slice(root.path === "/" ? 1 : root.path.length + 1).split("/").slice(0, -1).forEach(s => { p = (p === "/" ? "" : p) + "/" + s; add(); });
        open = o;
        follow.restart();
    }
    function again() { Object.keys(open).forEach(load); }
    Connections { target: nav.app; function onDirChanged() { nav.reveal(); } function onShowHiddenChanged() { nav.again(); } }
    Connections { target: nav.app.engine; function onWrote() { refresh.restart(); } }
    Timer { id: refresh; interval: 500; onTriggered: nav.again() }
    Component.onCompleted: { setOpen(app.homeDir, true); reveal(); }
    // current folder, always visible in the tree
    Timer {
        id: follow
        interval: 250
        onTriggered: {
            const it = tree.itemAt(nav.nodes.findIndex(n => n.path === nav.app.dir));
            if (!it) return;
            const y = it.mapToItem(col, 0, 0).y;
            if (y < flick.contentY) flick.contentY = Math.max(0, y - 30);
            else if (y + it.height > flick.contentY + flick.height) flick.contentY = Math.min(flick.contentHeight - flick.height, y + it.height - flick.height + 30);
        }
    }

    // ── sections: click the header to collapse ──
    component Section: Column {
        id: sect
        property string key: ""
        property string title: ""
        readonly property bool folded: !!nav.app.prefs.get("folded")[key]
        default property alias rows: inner.data
        property alias head: head
        width: col.width
        Item {
            id: head
            width: parent.width; height: 34
            Row {
                x: 16; anchors.bottom: parent.bottom; anchors.bottomMargin: 7; spacing: 8
                Rectangle { visible: Theme.angular; width: 2; height: 11; color: Theme.red; anchors.verticalCenter: parent.verticalCenter }
                Text { text: sect.title; color: headMouse.containsMouse ? Theme.cream : Theme.muted; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 12; font.letterSpacing: Theme.angular ? 1.6 : 0.5 }
                VIcon { anchors.verticalCenter: parent.verticalCenter; name: "tri"; size: 6; color: Theme.muted; rotation: sect.folded ? 0 : 90; visible: headMouse.containsMouse || sect.folded }
            }
            MouseArea {
                id: headMouse
                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                onClicked: { const f = Object.assign({}, nav.app.prefs.get("folded")); f[sect.key] = !f[sect.key]; nav.app.prefs.set("folded", f); }
            }
        }
        Column { id: inner; visible: !sect.folded; width: parent.width }
    }

    Flickable {
        id: flick
        anchors.left: parent.left; anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: foot.top
        contentHeight: col.implicitHeight + 10
        clip: true; boundsBehavior: Flickable.StopAtBounds
        Column {
            id: col
            width: flick.width
            Section {
                key: "quick"; title: qsTr("Quick access").toUpperCase()
                NavRow { app: nav.app; label: qsTr("Recent"); path: nav.places.recent; icon: "clock" }
                NavRow { app: nav.app; label: qsTr("Starred"); path: nav.places.starred; icon: "starLine" }
                Repeater { model: nav.places.list; NavRow { required property var modelData; app: nav.app; label: modelData.label; path: modelData.path; icon: modelData.icon } }
            }
            Section {
                id: favs
                key: "fav"; title: qsTr("Bookmarks").toUpperCase()
                // dropping a folder onto the header adds it to favorites
                DropArea { parent: favs.head; anchors.fill: parent; onEntered: d => d.accepted = d.hasUrls && d.urls.length === 1; onDropped: ev => { nav.app.actions.act("fav:" + Format.fromUrl(ev.urls[0])); ev.accept(Qt.LinkAction); } }
                Repeater { model: nav.places.favorites; NavRow { required property var modelData; app: nav.app; label: modelData.label; path: modelData.path; icon: "star" } }
                Text {
                    visible: !nav.places.favorites.length
                    x: 22; width: col.width - 36; bottomPadding: 6; wrapMode: Text.Wrap
                    text: qsTr("Drag a folder here, or press Ctrl+B inside it."); color: Theme.creamA(0.45); font.family: Theme.ui; font.pixelSize: 12
                }
            }
            Section {
                key: "drives"; title: qsTr("Drives").toUpperCase(); visible: !nav.railed
                Repeater {
                    model: nav.app.drives.list
                    NavRow {
                        id: drive
                        required property var modelData
                        readonly property bool busy: modelData.dev !== "" && nav.app.drives.busyDev === modelData.dev
                        app: nav.app; label: modelData.label; icon: modelData.icon
                        path: modelData.mounted ? modelData.path : ""
                        used: modelData.mounted ? modelData.used : -1
                        note: busy ? "…" : modelData.mounted ? qsTr("%1 free").arg(Format.human(modelData.free)) : qsTr("Open")
                        menu: () => Menus.drive(modelData)
                        opacity: modelData.mounted || hot ? 1 : 0.6
                        onClicked: if (!modelData.mounted) nav.app.drives.mount(modelData.dev)
                        BarButton { visible: drive.modelData.eject && drive.modelData.mounted; implicitWidth: 24; implicitHeight: 24; icon: "eject"; tip: qsTr("Eject"); onActivated: nav.app.actions.act("eject:" + drive.modelData.dev) }
                    }
                }
            }
            Section {
                key: "tree"; title: qsTr("Folders").toUpperCase()
                Repeater {
                    id: tree
                    model: nav.nodes.length
                    NavRow {
                        required property int index
                        readonly property var n: nav.nodes[index] || ({ name: "", path: "", icon: "folder", depth: 0, kids: false })
                        app: nav.app; label: n.name; path: n.path; icon: n.icon; depth: n.depth; canOpen: n.kids; isOpen: !!nav.open[n.path]
                        onToggled: nav.setOpen(n.path, !isOpen)
                    }
                }
            }
        }
    }
    ScrollBar { target: flick; anchors.right: parent.right; anchors.top: flick.top; anchors.bottom: flick.bottom; opacity: over.hovered ? 1 : 0 }
    HoverHandler { id: over }
    Column {
        id: foot
        anchors.bottom: parent.bottom; anchors.bottomMargin: 4; width: parent.width
        Rectangle { width: parent.width; height: 1; color: Theme.creamA(0.08) }
        NavRow { app: nav.app; label: qsTr("Disk usage"); icon: "drive"; onClicked: nav.app.actions.act("space") }
        NavRow { app: nav.app; label: qsTr("Trash"); path: nav.app.trashDir; icon: "trash" }
    }
    Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Theme.creamA(0.07) }
    MouseArea {
        anchors.right: parent.right; width: 6; height: parent.height; cursorShape: Qt.SizeHorCursor; preventStealing: true
        property real startX: 0
        property real startW: 0
        onPressed: ev => { startX = mapToItem(null, ev.x, 0).x; startW = nav.width; }
        onPositionChanged: ev => { if (pressed) nav.app.navW = Math.round(Math.max(190, Math.min(420, startW + mapToItem(null, ev.x, 0).x - startX))); }
        onReleased: nav.app.prefs.set("navW", nav.app.navW)
    }
}
