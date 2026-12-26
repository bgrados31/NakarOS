import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre
import ".."

// Themes and widgets. Four views depending on `app.anchorId`: the theme gallery, inside a theme (theme "ID"),
// the theme studio ("edit:ID"), and all widgets ("widgets"). Because they are in history, "Back" works across them.
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false
    width: parent ? parent.width : 600
    spacing: 24

    readonly property var ap: app && app.be ? app.be.appearance || ({}) : ({})
    readonly property bool dark: !!ap.mode && ap.mode.now === "dark"
    readonly property string spot: app ? app.anchorId : ""
    readonly property string editingId: spot.indexOf("edit:") === 0 ? spot.slice(5) : ""
    readonly property var inside: editingId ? null : store.theme(spot)
    readonly property string view: editingId ? "edit" : inside ? "theme" : spot === "widgets" ? "widgets" : "themes"
    readonly property var meta: inside ? metaOf(inside) : null
    readonly property var others: inside ? store.themes.filter(t => t.id !== inside.id) : []
    readonly property bool insideOwn: isOwn(inside)
    readonly property alias studio: studioView
    property string chosen: ""               // the widget with its options open
    property string pendingBase: ""
    onSpotChanged: {
        chosen = "";
        if (spot === "create") Qt.callLater(() => openCreate(""));
        else if (spot === "import") Qt.callLater(() => startImport());
    }

    readonly property WidgetStore store: WidgetStore { app: root.app }
    Component.onCompleted: Qt.callLater(() => {
        store.reload();
        if (spot === "create") openCreate("");
        else if (spot === "import") startImport();
    })

    function refreshAll() {
        store.reload();
        if (app && app.be) app.be.loadArea("appearance", true);
    }
    function metaOf(t) { return !t ? null : (ap.themes || []).find(m => m.path === t.path || m.id === t.id) || null; }
    function isOwn(t) { const m = metaOf(t); return !!m && m.own === true; }
    function activeThemeId() {
        var cur = store.themes.find(t => t.active);
        return cur ? cur.id : (store.themes.length ? store.themes[0].id : "tide");
    }
    function themeNameOf(id) {
        var t = store.theme(id);
        return t ? t.name : id;
    }
    function openCreate(baseId, suggestedName) {
        pendingBase = baseId || activeThemeId();
        createNameField.text = suggestedName || qsTr("My theme");
        createDlg.error = "";
        createDlg.shown = true;
        createNameField.input.forceActiveFocus();
        createNameField.input.selectAll();
    }
    function createTheme(baseId, name) {
        if (!app || themeOpProc.running) return;
        themeOpProc.op = "create";
        themeOpProc.errText = "";
        themeOpProc.command = app.nakar("desktop", "themes", "create", baseId, name);
        themeOpProc.running = true;
    }
    function startImport() {
        if (!app) return;
        app.ask.confirm(
            qsTr("Import theme"),
            qsTr("A theme can include code. Only open it if you trust who gave it to you."),
            function() {
                app.chooser.files(Quickshell.env("HOME"), function(paths) {
                    if (paths && paths.length) importThemeFile(paths[0]);
                }, {
                    title: qsTr("Import theme"),
                    filters: [{ name: qsTr("NakarOS themes"), globs: ["*.nakartheme", "*.zip"] }]
                });
            },
            qsTr("Import")
        );
    }
    function importThemeFile(path) {
        if (!app || themeOpProc.running) return;
        themeOpProc.op = "import";
        themeOpProc.errText = "";
        themeOpProc.command = app.nakar("desktop", "themes", "import", path);
        themeOpProc.running = true;
    }
    function exportTheme(id, destPath) {
        if (!app || themeOpProc.running) return;
        var out = String(destPath || "");
        if (out && !/\.(nakartheme|zip)$/i.test(out)) out += ".nakartheme";
        themeOpProc.op = "export";
        themeOpProc.errText = "";
        themeOpProc.command = app.nakar("desktop", "themes", "export", id, out);
        themeOpProc.running = true;
    }
    function deleteTheme(id) {
        if (!app || themeOpProc.running) return;
        themeOpProc.op = "delete";
        themeOpProc.errText = "";
        themeOpProc.command = app.nakar("desktop", "themes", "delete", id);
        themeOpProc.running = true;
    }
    function setMoment(id, kind, on) {
        if (!app || momentProc.running) return;
        momentProc.command = app.nakar("desktop", "themes", "moment", id, kind, on ? "on" : "off");
        momentProc.running = true;
    }
    Process {
        id: momentProc
        stderr: StdioCollector { id: momentErr }
        onExited: code => { if (code !== 0) root.app.toast.show(momentErr.text.trim() || qsTr("Could not complete action"), true); root.store.reload(); }
    }
    function themeMenu(from, t) {
        var items = [
            { label: qsTr("Duplicate"), icon: "copy", fn: () => root.openCreate(t.id, qsTr("Copy of %1").arg(t.name)) },
            { label: qsTr("Export"), icon: "share", fn: () => {
                root.app.chooser.save(Quickshell.env("HOME"), t.id + ".nakartheme", function(dest) {
                    if (dest) root.exportTheme(t.id, dest);
                }, {
                    title: qsTr("Export theme"),
                    filters: [{ name: qsTr("NakarOS themes"), globs: ["*.nakartheme", "*.zip"] }]
                });
            } },
            { sep: true },
            {
                label: t.active ? qsTr("Delete (in use)") : qsTr("Delete"),
                icon: "trash",
                fn: () => {
                    if (t.active) {
                        root.app.toast.show(qsTr("This is the theme you’re using. Switch to another one before deleting it"), true);
                        return;
                    }
                    root.app.ask.confirm(
                        qsTr("Delete theme"),
                        qsTr("\"%1\" will be moved to Trash.").arg(t.name),
                        () => root.deleteTheme(t.id),
                        qsTr("Delete")
                    );
                }
            }
        ];
        app.openPick(from, items, true);
    }

    Process {
        id: themeOpProc
        property string op: ""
        property string outText: ""
        property string errText: ""
        stdout: StdioCollector { onStreamFinished: themeOpProc.outText = text.trim() }
        stderr: StdioCollector { onStreamFinished: themeOpProc.errText = text.trim() }
        onExited: code => {
            var curOp = op;
            var rawOut = outText;
            var rawErr = errText;
            op = ""; outText = ""; errText = "";
            if (code !== 0) {
                if (curOp === "create" && createDlg.shown) createDlg.error = rawErr || qsTr("Could not create theme");
                else if (root.app) root.app.toast.show(rawErr || qsTr("Could not complete action"), true);
                return;
            }
            var data = {};
            try { data = JSON.parse(rawOut); } catch (e) {}
            root.refreshAll();
            if (curOp === "create") {
                createDlg.shown = false;
                if (data.id && root.app) root.app.go("themes", "edit:" + data.id, true);
            } else if (curOp === "import") {
                if (root.app) root.app.toast.show(data.name ? qsTr("Theme \"%1\" imported").arg(data.name) : qsTr("Theme imported"), false);
            } else if (curOp === "export") {
                if (root.app) root.app.toast.show(qsTr("Theme exported"), false);
            } else if (curOp === "delete") {
                if (root.app) {
                    root.app.toast.show(qsTr("Theme moved to trash"), false);
                    root.app.go("themes", "", true);
                }
            }
        }
    }

    Dialog {
        id: createDlg
        title: qsTr("Create a theme")
        subtitle: qsTr("Choose a name and a base theme to start from.")
        accept: qsTr("Create")
        canAccept: createNameField.text.trim().length > 0 && !themeOpProc.running
        onAccepted: root.createTheme(root.pendingBase || root.activeThemeId(), createNameField.text.trim())
        Column {
            width: parent.width; spacing: 12
            TextField {
                id: createNameField
                width: parent.width
                hint: qsTr("Theme name")
                onAccepted: if (createDlg.canAccept) createDlg.accepted()
            }
            PickRow {
                text: qsTr("Start from")
                value: root.themeNameOf(root.pendingBase || root.activeThemeId())
                onOpened: from => {
                    root.app.openPick(from, root.store.themes.map(t => ({
                        label: t.name,
                        on: t.id === (root.pendingBase || root.activeThemeId()),
                        fn: () => { root.pendingBase = t.id; }
                    })), true);
                }
            }
        }
    }
    function backOf(t) {
        const m = metaOf(t), w = String(ap.wallpaper || "");
        if (!m) return "";
        if (t.active && w.startsWith("/")) return w;
        const own = t.active && w ? (m.wallpapers || []).find(x => "theme:" + x.id === w) : null;
        if (own) return decodeURIComponent(String(dark && own.night ? own.night : own.day).replace("file://", ""));
        return dark && m.wallpaperNight ? m.wallpaperNight : m.wallpaper || "";
    }
    function countText(n) { return n === 0 ? qsTr("No widgets") : n === 1 ? qsTr("1 widget") : qsTr("%1 widgets").arg(n); }
    function stateText(t) { const n = countText(store.count(t.id)); return t.active ? qsTr("In use · %1").arg(n) : n; }
    function origin(w) { return w.global ? qsTr("Global") : inside && w.owner === inside.id ? qsTr("From this theme") : qsTr("From %1").arg(w.ownerName); }
    function use(t) {
        const before = ap.activeTheme;
        app.applyChange("appearance", "apply", { theme: t.path }, () => { if (before) app.be.call("appearance", "apply", { theme: before }, () => store.reload()); },
                        qsTr("Theme changed"), () => store.reload());
    }
    function more(from, w) {
        const t = inside, list = [{ label: qsTr("Above windows"), icon: "up", on: w.above === true, fn: () => store.put(t.id, w.use, { above: w.above !== true }) }];
        if (others.length) list.push({ sep: true });
        for (const o of others) {
            const on = store.on(o.id, w.use);
            list.push({ label: qsTr("Also use in %1").arg(o.name), icon: on ? "check" : "palette", on: on, fn: () => store.put(o.id, w.use, { enabled: !on }) });
        }
        if (!w.fromTheme) list.push({ sep: true }, { label: qsTr("Remove from this theme"), icon: "trash", fn: () => store.remove(t.id, w.use) });
        else if (w.changed) list.push({ sep: true }, { label: qsTr("Reset to defaults"), icon: "undo", fn: () => store.remove(t.id, w.use) });
        app.openPick(from, list, true);
    }

    // ==================== Theme studio ====================
    ThemeStudio {
        id: studioView
        visible: root.view === "edit"
        width: parent.width
        app: root.app
        store: root.store
        themeId: root.editingId
        slim: root.slim
        low: root.low
        onThemeChanged: root.refreshAll()
    }

    // ==================== Cabecera ====================
    PageHeader {
        visible: root.view !== "edit"
        app: root.app
        slim: root.slim
        title: root.inside ? root.inside.name : qsTr("Themes and widgets")
        subtitle: root.inside ? root.stateText(root.inside)
            : root.view === "widgets" ? qsTr("Choose which themes show each widget. Each theme remembers its own and gives them its style.")
            : qsTr("Open a theme to look inside, use it and choose its widgets.")
        extra: [
            RoundButton { visible: root.view === "themes"; size: 36; soft: true; icon: "palette"; label: root.slim ? "" : qsTr("Find more"); tip: qsTr("Themes, wallpapers, and lock screens from people"); onClicked: Quickshell.execDetached(root.app.nakar("app", "themes", "theme")) },
            RoundButton { visible: root.view === "themes"; size: 36; soft: true; icon: "download"; label: root.slim ? "" : qsTr("Import"); tip: qsTr("Import theme"); onClicked: root.startImport() },
            RoundButton { visible: !!root.inside; size: 36; soft: true; icon: "grid"; label: root.slim ? "" : qsTr("All themes"); tip: root.slim ? qsTr("All themes") : ""; onClicked: root.app.go("themes", "", true) },
            RoundButton { visible: !!root.inside && root.insideOwn; size: 36; soft: true; icon: "brush"; label: root.slim ? "" : qsTr("Edit"); tip: qsTr("Edit theme"); onClicked: root.app.go("themes", "edit:" + root.inside.id, true) },
            RoundButton { visible: !!root.inside && !root.insideOwn; size: 36; soft: true; icon: "plus"; label: root.slim ? "" : qsTr("Create one from this"); tip: qsTr("Create one from this"); onClicked: root.openCreate(root.inside.id) },
            RoundButton { visible: !!root.inside && root.inside.active; size: 36; filled: true; icon: "sliders"; label: root.slim ? "" : qsTr("Arrange on the desktop"); tip: root.slim ? qsTr("Arrange on the desktop") : ""; onClicked: root.store.place() },
            RoundButton { visible: !!root.inside && !root.inside.active; size: 36; filled: true; icon: "check"; label: qsTr("Use this theme"); onClicked: root.use(root.inside) },
            RoundButton { id: themeMoreBtn; visible: !!root.inside && root.insideOwn; size: 36; soft: true; icon: "more"; tip: qsTr("More actions"); onClicked: root.themeMenu(themeMoreBtn, root.inside) }
        ]
    }
    Item {
        visible: root.view === "themes" || root.view === "widgets"
        width: parent.width; height: tabs.height
        Segments {
            id: tabs
            options: [{ id: "themes", label: qsTr("Themes"), icon: "palette" }, { id: "widgets", label: qsTr("All widgets"), icon: "grid" }]
            current: root.view
            onPicked: id => { if (id !== root.view) root.app.go("themes", id === "widgets" ? id : "", true); }
        }
    }

    // ==================== Gallery ====================
    Item {
        visible: root.view === "themes"
        width: parent.width; height: shelf.tall(root.store.themes.length + 1, shelf.card)
        Columns { id: shelf; readonly property real card: Math.round(w * 9 / 16) + 46; width: root.width; want: 300; least: 1 }
        Repeater {
            model: root.view === "themes" ? root.store.themes.length : 0
            Item {
                id: card
                required property int index
                readonly property var t: root.store.themes[index]
                objectName: "edge"
                x: shelf.cellX(index); y: shelf.cellY(index, shelf.card); width: shelf.w; height: shelf.card
                activeFocusOnTab: true
                Accessible.role: Accessible.Button; Accessible.name: t.name
                Keys.onReturnPressed: root.app.go("themes", t.id, true)
                Keys.onSpacePressed: root.app.go("themes", t.id, true)
                ThemeScene { id: view; width: parent.width; height: Math.round(width * 9 / 16); live: false; meta: root.metaOf(card.t); back: root.backOf(card.t); darkMode: root.dark; widgets: card.t.widgets.filter(w => w.enabled && !w.missing); infoOf: root.store.info }
                Rectangle { anchors.fill: view; radius: Theme.r(20); color: "transparent"; border { width: card.t.active || card.activeFocus ? 3 : over.containsMouse ? 2 : 0; color: card.t.active || card.activeFocus ? Theme.red : Theme.creamA(0.3) } }
                Rectangle { visible: card.t.active; anchors { right: view.right; top: view.top; margins: 12 } width: 26; height: 26; radius: Theme.r(13); color: Theme.red; VIcon { anchors.centerIn: parent; name: "check"; size: 15; color: Theme.redText } }
                Say { y: view.height + 8; width: parent.width; size: 14; strong: 640; text: card.t.name }
                Say { y: view.height + 27; width: parent.width; quiet: true; size: 12.5; text: root.stateText(card.t) }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.go("themes", card.t.id, true) }
            }
        }
        // Last card: Create a theme (same size as the others)
        Item {
            id: createCard
            readonly property int idx: root.store.themes.length
            objectName: "edge"
            x: shelf.cellX(idx); y: shelf.cellY(idx, shelf.card); width: shelf.w; height: shelf.card
            activeFocusOnTab: true
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Create a theme")
            Keys.onReturnPressed: root.openCreate("")
            Keys.onSpacePressed: root.openCreate("")
            Rectangle {
                id: createBox
                width: parent.width; height: Math.round(width * 9 / 16); radius: Theme.r(20)
                color: Theme.fade(Theme.panel, createMa.containsMouse ? 0.92 : 0.62)
                border { width: createCard.activeFocus ? 2.5 : 1.5; color: createCard.activeFocus || createMa.containsMouse ? Theme.red : Theme.creamA(0.16) }
                Column {
                    anchors.centerIn: parent; spacing: 8
                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: 44; height: 44; radius: Theme.r(22)
                        color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                        VIcon { anchors.centerIn: parent; name: "plus"; size: 22; color: Theme.accentText }
                    }
                }
            }
            Say { y: createBox.height + 8; width: parent.width; size: 14; strong: 640; text: qsTr("Create a theme") }
            Say { y: createBox.height + 27; width: parent.width; quiet: true; size: 12.5; text: qsTr("Starting from an existing one") }
            MouseArea { id: createMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.openCreate("") }
        }
    }

    // ==================== Inside a theme ====================
    Duo {
        id: pair
        visible: !!root.inside
        width: parent.width; want: 440
        ThemeScene {
            id: desk
            width: parent ? parent.width : 0; height: implicitHeight
            meta: root.meta; back: root.inside ? root.backOf(root.inside) : ""; darkMode: root.dark
            widgets: root.inside ? root.inside.widgets.filter(w => w.enabled && !w.missing) : []
            infoOf: root.store.info; chosen: root.chosen
            onPicked: use => root.chosen = root.chosen === use ? "" : use
        }
        side: Item {
            id: mine
            readonly property var rows: root.inside ? root.inside.widgets.filter(w => !w.missing) : []
            width: parent ? parent.width : 0
            height: Math.max(implicitHeight, pair.split ? desk.height : rows.length ? 0 : 220)
            implicitHeight: body.height + 16
            Slab { anchors.fill: parent }
            Blank { visible: root.store.ready && mine.rows.length === 0; icon: "grid"; title: ""; text: qsTr("This theme has no widgets yet. Add any you like from the list.") }
            Column {
                id: body
                x: 8; y: 8; width: parent.width - 16
                Repeater {
                    model: mine.rows.length
                    Column {
                        id: row
                        required property int index
                        readonly property var w: mine.rows[index] || ({ use: "" })
                        readonly property var info: root.store.info(w.use) || ({ name: "", options: [], global: true })
                        readonly property bool open: root.chosen === w.use
                        width: body.width
                        Item {
                            width: parent.width; height: 60
                            Rectangle { anchors.fill: parent; radius: Theme.r(12); color: row.open ? Theme.fade(Theme.red, 0.12) : Theme.creamA(line.containsMouse ? 0.05 : 0) }
                            MouseArea { id: line; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.chosen = row.open ? "" : row.w.use }
                            WidgetPhoto { id: shot; x: 10; anchors.verticalCenter: parent.verticalCenter; width: 72; height: 44; air: 4; info: row.info; opacity: row.w.enabled ? 1 : 0.45 }
                            Column {
                                anchors { left: shot.right; leftMargin: 12; right: hand.left; rightMargin: 8; verticalCenter: parent.verticalCenter } spacing: 1
                                Say { width: parent.width; size: 13.5; strong: 580; text: row.info.name }
                                Say { width: parent.width; quiet: true; size: 12; text: root.origin(row.info) }
                            }
                            Row {
                                id: hand
                                anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } spacing: 4
                                RoundButton { id: dots; anchors.verticalCenter: parent.verticalCenter; size: 32; icon: "more"; tip: qsTr("Share and more"); onClicked: root.more(dots, row.w) }
                                Switch { anchors.verticalCenter: parent.verticalCenter; on: row.w.enabled === true; name: row.info.name; onToggled: root.store.put(root.inside.id, row.w.use, { enabled: !row.w.enabled }) }
                            }
                        }
                        Column {
                            visible: row.open; width: parent.width; bottomPadding: 8
                            WidgetOptions { visible: row.info.options.length > 0; width: parent.width; schema: row.open ? row.info.options : []; values: row.w.options || ({}); onChanged: v => root.store.put(root.inside.id, row.w.use, { options: v }) }
                            Say { visible: !row.info.options.length; x: 10; width: parent.width - 20; height: 40; verticalAlignment: Text.AlignVCenter; quiet: true; size: 12.5; text: qsTr("Nothing to adjust.") }
                        }
                    }
                }
            }
        }
    }
    // The screens this theme fills: signing in, loading, and leaving
    Section {
        id: screens
        readonly property var list: root.inside && root.inside.moments || []
        visible: !!root.inside && list.length > 0
        width: parent.width
        title: qsTr("Its full-screen moments")
        Repeater {
            model: screens.list.length
            FieldRow {
                id: spell
                required property int index
                readonly property var m: screens.list[index] || ({ kind: "", on: false })
                text: m.kind === "boot" ? qsTr("When you turn on the computer") : m.kind === "enter" ? qsTr("When you sign in") : m.kind === "reload" ? qsTr("When the desktop loads") : qsTr("When you turn off, restart, or sign out")
                hint: m.kind === "boot" ? qsTr("While it starts, before you sign in. Changes show the next time") : m.kind === "enter" ? qsTr("Covers the desktop while it gets ready") : m.kind === "reload" ? qsTr("When you switch to this theme or start the desktop again") : qsTr("Press any key to skip it. It never slows the computer down")
                RoundButton { visible: root.inside && root.inside.active && spell.m.kind !== "boot"; anchors.verticalCenter: parent.verticalCenter; size: 32; icon: "play"; tip: qsTr("See it"); onClicked: Quickshell.execDetached(root.app.nakar("desktop", "moment", spell.m.kind)) }
                Switch { anchors.verticalCenter: parent.verticalCenter; on: spell.m.on === true; name: spell.text; onToggled: root.setMoment(root.inside.id, spell.m.kind, !spell.m.on) }
            }
        }
    }
    Column {
        id: spare
        readonly property var list: root.inside ? root.store.catalog.filter(w => !root.store.placed(root.inside.id, w.use)) : []
        visible: list.length > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Add to this theme"); count: String(spare.list.length) }
        Item {
            width: parent.width; height: grid.tall(spare.list.length, 176)
            Columns { id: grid; width: root.width; want: 220; least: 1 }
            Repeater {
                model: spare.list.length
                Slab {
                    id: extra
                    required property int index
                    readonly property var w: spare.list[index] || ({ name: "", global: true })
                    function add() { root.store.put(root.inside.id, w.use, { enabled: true }); }
                    x: grid.cellX(index); y: grid.cellY(index, 176); width: grid.w; height: 176
                    hot: touch.containsMouse; focused: activeFocus
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button; Accessible.name: qsTr("Add %1").arg(w.name)
                    Keys.onReturnPressed: add()
                    Keys.onSpacePressed: add()
                    WidgetPhoto { x: 10; y: 10; width: parent.width - 20; height: 106; info: extra.w }
                    Column {
                        anchors { left: parent.left; leftMargin: 14; right: plus.left; rightMargin: 8 } y: 125; spacing: 1
                        Say { width: parent.width; size: 13.5; strong: 580; text: extra.w.name }
                        Say { width: parent.width; quiet: true; size: 12; text: root.origin(extra.w) }
                    }
                    Rectangle { id: plus; anchors { right: parent.right; rightMargin: 12 } y: 127; width: 32; height: 32; radius: Theme.r(16); color: extra.hot ? Theme.red : Theme.creamA(0.08); VIcon { anchors.centerIn: parent; name: "plus"; size: 16; color: extra.hot ? Theme.redText : Theme.cream } }
                    MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: extra.add() }
                }
            }
        }
    }

    // ==================== All widgets ====================
    Repeater {
        model: root.view !== "widgets" ? [] : [
            { title: qsTr("Global widgets"), list: root.store.catalog.filter(w => w.global) },
            { title: qsTr("From themes"), list: root.store.catalog.filter(w => !w.global) }].filter(g => g.list.length)
        Section {
            id: group
            required property var modelData
            title: modelData.title; count: String(modelData.list.length)
            Repeater {
                model: group.modelData.list
                Item {
                    id: item
                    required property var modelData
                    readonly property bool many: root.slim || root.store.themes.length > 4
                    readonly property int used: root.store.themes.filter(t => root.store.on(t.id, modelData.use)).length
                    width: parent ? parent.width : 0; height: Math.max(80, field.height + 12)
                    WidgetPhoto { id: small; x: 10; y: 10; width: 96; height: 60; air: 5; info: item.modelData }
                    FieldRow {
                        id: field
                        x: small.x + small.width + 2; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter
                        text: item.modelData.name
                        hint: item.modelData.global ? item.modelData.description : qsTr("From %1").arg(item.modelData.ownerName) + (item.modelData.description ? " · " + item.modelData.description : "")
                        Repeater {
                            model: item.many ? 0 : root.store.themes.length
                            RoundButton {
                                required property int index
                                readonly property var t: root.store.themes[index]
                                size: 32; soft: true
                                on: root.store.on(t.id, item.modelData.use)
                                icon: on ? "check" : "plus"; label: t.name
                                tip: on ? qsTr("Remove from %1").arg(t.name) : qsTr("Use in %1").arg(t.name)
                                onClicked: root.store.put(t.id, item.modelData.use, { enabled: !on })
                            }
                        }
                        RoundButton {
                            id: pick
                            visible: item.many
                            size: 32; soft: true; icon: "palette"
                            label: item.used === 0 ? qsTr("Choose themes") : item.used === 1 ? qsTr("In 1 theme") : qsTr("In %1 themes").arg(item.used)
                            onClicked: root.app.openPick(pick, root.store.themes.map(t => {
                                const on = root.store.on(t.id, item.modelData.use);
                                return { label: t.name, icon: on ? "check" : "palette", on: on, fn: () => root.store.put(t.id, item.modelData.use, { enabled: !on }) };
                            }), true)
                        }
                    }
                }
            }
        }
    }
}
