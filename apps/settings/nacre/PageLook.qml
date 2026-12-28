import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre
import ".."

// Pages 5, 6, 7, and 8 in Nacre: Appearance, Desktop & Bar, Windows & Desktops, and Notifications.
// All with Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows), Segments { even: true },
// and Hot Corners inside the screen frame (176 = 4 rows - 16, 12 px padding).
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property string pid: app ? app.pageId : "appearance"
    readonly property var ap: app && app.be && app.be.appearance ? app.be.appearance : ({})
    readonly property var esc: app && app.be && app.be.desktop ? app.be.desktop : ({})
    readonly property var come: app && app.be && app.be.windows ? app.be.windows : ({})
    readonly property var ntf: app && app.be && app.be.notifications ? app.be.notifications : ({})

    property string notifFilter: ""

    readonly property var notifApps: {
        var arr = (ntf.apps || []).filter(function(a) {
            var low = ((a.name || "") + " " + (a.id || "")).toLowerCase();
            if (low.indexOf("akonadi") >= 0 || low.indexOf("merkuro") >= 0 || low.indexOf("kmail") >= 0 || low.indexOf("centro de ") >= 0 || low.indexOf("administrar impresión") >= 0) return false;
            var q = notifFilter.trim().toLowerCase();
            return !q || low.indexOf(q) >= 0;
        });
        return arr.slice(0, 24);
    }

    function cornerLabel(v) {
        if (v === "overview") return qsTr("Overview");
        if (v === "showDesktop") return qsTr("Show desktop");
        if (v === "lock") return qsTr("Lock");
        if (v === "krunner") return qsTr("Search launcher");
        if (v === "activities") return qsTr("Activities");
        if (v === "launcher") return qsTr("Applications");
        return qsTr("None", "corner");
    }

    function openCornerMenu(from, key, cur) {
        var opts = [
            { id: "none", l: qsTr("None", "corner") },
            { id: "overview", l: qsTr("Overview") },
            { id: "showDesktop", l: qsTr("Show desktop") },
            { id: "lock", l: qsTr("Lock screen") },
            { id: "krunner", l: qsTr("Quick search") },
            { id: "activities", l: qsTr("Activities") },
            { id: "launcher", l: qsTr("App launcher") }
        ];
        root.app.openPick(from, opts.map(function(o) {
            return {
                label: o.l,
                on: cur === o.id,
                fn: function() {
                    var c = {}; c[key] = o.id;
                    root.app.applyChange("windows", "apply", { corners: c }, null, qsTr("Hot corner updated"));
                }
            };
        }));
    }

    readonly property var wallTheme: (ap.themes || []).find(t => t.path === ap.activeTheme) || null
    function setWallpaper(id) {
        const before = ap.wallpaper || "";
        app.applyChange("appearance", "apply", { wallpaper: id }, () => app.be.call("appearance", "apply", { wallpaper: before }), qsTr("Wallpaper changed"));
    }
    function desktopsText(n) { return n === 1 ? qsTr("1 desktop") : qsTr("%1 desktops").arg(n); }
    function rowsText(r) { return r === 1 ? qsTr("1 row") : qsTr("%1 rows").arg(r); }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.pid === "appearance" ? qsTr("Appearance")
            : root.pid === "desktop" ? qsTr("Desktop & bar")
            : root.pid === "windows" ? qsTr("Windows & desktops")
            : qsTr("Notifications")
        subtitle: root.pid === "appearance"
            ? qsTr("Choose day and night colors, the wallpaper and the text size.")
            : root.pid === "desktop"
            ? qsTr("Where the top bar and the dock go, and when they hide.")
            : root.pid === "windows"
            ? qsTr("How windows snap, what screen corners do, and how many desktops you use.")
            : qsTr("Silence alerts when you need to focus and choose which apps can notify you.")
        resettable: true
        modifiedCount: root.app ? root.app.be.modifiedList(root.pid).length : 0
    }

    // ==================== PAGE 5: APPEARANCE (Pairs) ====================
    Pairs {
        visible: root.pid === "appearance"
        width: parent.width

        // Row 1 (full width): the theme's wallpapers and the custom one
        ASection {
            whole: true
            app: root.app; anchorId: "background"
            title: qsTr("Wallpaper")
            tools: [
                RoundButton {
                    size: 28; soft: true; icon: "image"; label: qsTr("Choose image")
                    onClicked: root.app.chooser.open(qsTr("Choose wallpaper"), function(paths) {
                        if (paths && paths.length) root.setWallpaper(paths[0]);
                    })
                }
            ]
            FieldRow {
                below: WallpaperPicker {
                    width: parent.width
                    want: 190; tall: 104; loose: false
                    list: root.wallTheme ? root.wallTheme.wallpapers : []
                    chosen: root.ap.wallpaper || ""
                    own: chosen.startsWith("/") ? chosen : ""
                    onPicked: id => root.setWallpaper(id)
                }
            }
        }

        // Row 2 left: Colors and effects
        ASection {
            app: root.app; anchorId: "mode"
            title: qsTr("Colors and effects")
            FieldRow {
                text: qsTr("Mode")
                Segments {
                    even: true; pad: 10
                    options: [
                        { id: "light", label: qsTr("Light") },
                        { id: "dark", label: qsTr("Dark") },
                        { id: "auto", label: qsTr("Auto") }
                    ]
                    current: root.ap.mode ? (root.ap.mode.mode || "light") : "light"
                    onPicked: id => root.app.applyChange("appearance", "apply", { mode: id }, null, id === "dark" ? qsTr("Dark mode") : id === "auto" ? qsTr("Automatic mode") : qsTr("Light mode"))
                }
            }
            FieldRow {
                text: qsTr("Visual level")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "auto", label: qsTr("Auto") },
                        { id: "complete", label: qsTr("High") },
                        { id: "balanced", label: qsTr("Medium") },
                        { id: "light", label: qsTr("Lightweight") }
                    ]
                    current: root.ap.level || "auto"
                    onPicked: id => root.app.applyChange("appearance", "apply", { level: id }, null, qsTr("Visual level updated"))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Transparency & glass")
                hint: qsTr("Turn off to save battery")
                on: root.ap.transparency !== false
                onToggled: root.app.applyChange("appearance", "apply", { transparency: root.ap.transparency === false }, null, qsTr("Transparency updated"))
            }
            FieldRow {
                text: qsTr("Change it by itself")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "0", label: qsTr("No") },
                        { id: "30", label: qsTr("30 min") },
                        { id: "60", label: qsTr("1 h") },
                        { id: "120", label: qsTr("2 h") }
                    ]
                    current: root.ap.rotateEnabled ? String(root.ap.rotateMinutes || 30) : "0"
                    onPicked: id => root.app.applyChange("appearance", "apply", id === "0" ? { rotateEnabled: false } : { rotateEnabled: true, rotateMinutes: Number(id) }, null, qsTr("Wallpaper slideshow updated"))
                }
            }
        }

        // Row 2 right: Font and cursor
        ASection {
            app: root.app; anchorId: "lyrics"
            title: qsTr("Text and cursor")
            FieldRow {
                text: qsTr("Text size")
                value: qsTr("%1 pt").arg(root.ap.fontSize || 10)
                Vessel {
                    width: 140
                    value: Math.max(0, Math.min(1, ((Number(root.ap.fontSize) || 10) - 8) / 12))
                    live: false
                    onMoved: v => {
                        var pt = Math.round(8 + v * 12);
                        root.app.applyChange("appearance", "apply", { fontSize: pt }, null, qsTr("Text size: %1 pt").arg(pt));
                    }
                }
            }
            PickRow {
                width: parent.width
                icon: "cursor"
                text: qsTr("Cursor theme")
                readonly property var cNames: root.ap.cursorThemeNames || ({})
                value: cNames[root.ap.cursorTheme || "breeze_cursors"] || root.ap.cursorTheme || qsTr("Breeze")
                onOpened: from => {
                    var list = root.ap.cursorThemes || ["breeze_cursors"];
                    root.app.openPick(from, list.slice(0, 12).map(function(c) {
                        var lbl = cNames[c] || c;
                        return { label: lbl, on: c === root.ap.cursorTheme, fn: function() { root.app.applyChange("appearance", "apply", { cursorTheme: c }, null, qsTr("Cursor: %1").arg(lbl)); } };
                    }));
                }
            }
            FieldRow {
                text: qsTr("Cursor size")
                Segments {
                    even: true; pad: 10
                    options: ["24", "32", "40", "48"].map(function(s) { return { id: s, label: s }; })
                    current: String(root.ap.cursorSize || 24)
                    onPicked: id => root.app.applyChange("appearance", "apply", { cursorSize: Number(id) }, null, qsTr("%1 px cursor").arg(id))
                }
            }
        }

        // Row 3 (full width): what is seen with nobody there
        ASection {
            whole: true
            app: root.app; anchorId: "lock"
            title: qsTr("Lock screen and screensaver")
            tools: [RoundButton { visible: saver.present; size: 28; soft: true; icon: "eye"; label: qsTr("See the screensaver"); onClicked: saver.try_() }]
            PickRow {
                width: parent.width
                icon: "lock"
                text: qsTr("Lock screen", "noun")
                value: (root.locks.locks.find(k => k.id === root.locks.lock) || {}).name || ""
                onOpened: from => root.app.openPick(from, root.locks.locks.slice(0, 14).map(k => ({ label: k.name, on: k.id === root.locks.lock, fn: () => lockPut.go(k.id) }))
                    .concat([{ sep: true }, { label: qsTr("See them in Themes"), icon: "palette", fn: () => Quickshell.execDetached(root.app.nakar("app", "themes", "lock")) }]))
            }
            SaverRows { id: saver; bin: root.app ? root.app.bin : ""; onFailed: root.app.toast.show(qsTr("Could not complete action"), true) }
        }
    }

    // The lock screens there are, for the row of the section below
    property var locks: ({ locks: [], lock: "" })
    Process {
        id: lockTalk
        command: root.app ? root.app.nakar("desktop", "gallery", "local") : []
        running: root.pid === "appearance" && !!root.app
        stdout: StdioCollector { onStreamFinished: { try { root.locks = JSON.parse(text); } catch (e) {} } }
    }
    Process {
        id: lockPut
        function go(id) { command = root.app.nakar("desktop", "gallery", "lock", id.replace(/^own:/, "")); running = true; }
        onExited: code => { root.app.toast.show(code ? qsTr("Could not complete action") : qsTr("Lock screen changed. You’ll see it the next time you lock"), !!code); lockTalk.running = true; }
    }

    // ==================== PAGE 6: DESKTOP AND BAR (Pairs) ====================
    Pairs {
        visible: root.pid === "desktop"
        width: parent.width

        // Row 1 left: Bar (3 rows)
        ASection {
            app: root.app; anchorId: "bar"
            title: qsTr("Top bar")
            Toggle {
                width: parent.width
                text: qsTr("Show top bar")
                on: !(root.esc.bar && root.esc.bar.visible === false)
                onToggled: root.app.applyChange("desktop", "apply", { bar: { visible: root.esc.bar && root.esc.bar.visible === false } }, null, qsTr("Top bar visibility updated"))
            }
            FieldRow {
                text: qsTr("Position")
                Segments {
                    even: true; pad: 12
                    options: [
                        { id: "top", label: qsTr("Top") },
                        { id: "bottom", label: qsTr("Bottom") }
                    ]
                    current: root.esc.bar && root.esc.bar.edge === "bottom" ? "bottom" : "top"
                    onPicked: id => root.app.applyChange("desktop", "apply", { bar: { edge: id } }, null, id === "bottom" ? qsTr("Bar at bottom") : qsTr("Bar at top"))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Auto-hide")
                hint: qsTr("Makes room for maximized windows")
                on: !!(root.esc.bar && root.esc.bar.autoHide)
                onToggled: root.app.applyChange("desktop", "apply", { bar: { autoHide: !(root.esc.bar && root.esc.bar.autoHide) } }, null, qsTr("Top bar auto-hide updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Blend with maximized windows")
                hint: qsTr("Takes their color, their title and their buttons")
                on: !(root.esc.bar && root.esc.bar.blend === false)
                onToggled: root.app.applyChange("desktop", "apply", { bar: { blend: !!(root.esc.bar && root.esc.bar.blend === false) } }, null, qsTr("Top bar updated"))
            }
        }

        // Fila 1 derecha: Dock (4 filas)
        ASection {
            app: root.app; anchorId: "dock"
            title: qsTr("App dock")
            Toggle {
                width: parent.width
                text: qsTr("Show dock")
                on: !(root.esc.dock && root.esc.dock.visible === false)
                onToggled: root.app.applyChange("desktop", "apply", { dock: { visible: root.esc.dock && root.esc.dock.visible === false } }, null, qsTr("Dock visibility updated"))
            }
            FieldRow {
                text: qsTr("Edge")
                Segments {
                    even: true; pad: 10
                    options: [
                        { id: "bottom", label: qsTr("Bottom") },
                        { id: "left", label: qsTr("Left") },
                        { id: "right", label: qsTr("Right") }
                    ]
                    current: root.esc.dock ? (root.esc.dock.edge || "bottom") : "bottom"
                    onPicked: id => root.app.applyChange("desktop", "apply", { dock: { edge: id } }, null, qsTr("Dock position updated"))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Auto-hide")
                on: !!(root.esc.dock && root.esc.dock.autoHide)
                onToggled: root.app.applyChange("desktop", "apply", { dock: { autoHide: !(root.esc.dock && root.esc.dock.autoHide) } }, null, qsTr("Dock auto-hide updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Hide with maximized windows")
                hint: qsTr("It comes back at the edge of the screen")
                on: !(root.esc.dock && root.esc.dock.yields === false)
                onToggled: root.app.applyChange("desktop", "apply", { dock: { yields: !!(root.esc.dock && root.esc.dock.yields === false) } }, null, qsTr("Dock updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Show running apps")
                on: !(root.esc.dock && root.esc.dock.showRunning === false)
                onToggled: root.app.applyChange("desktop", "apply", { dock: { showRunning: root.esc.dock && root.esc.dock.showRunning === false } }, null, qsTr("Running apps in dock"))
            }
        }
    }

    // ==================== PAGE 7: WINDOWS AND DESKTOPS (Pairs — sample/shell.qml pattern) ====================
    Pairs {
        visible: root.pid === "windows"
        width: parent.width

        // Row 1 left: Tiling and borders (3 rows)
        ASection {
            app: root.app; anchorId: "mosaic"
            title: qsTr("Tiling & edges")
            Toggle {
                width: parent.width
                text: qsTr("Snap when dragging to screen edges")
                hint: qsTr("Splits the screen into halves or quarters")
                on: !(root.come.tiling && root.come.tiling.enabled === false)
                onToggled: root.app.applyChange("windows", "apply", { tiling: { enabled: root.come.tiling && root.come.tiling.enabled === false } }, null, qsTr("Edge tiling updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Maximize when dragged to top")
                on: !(root.come.tiling && root.come.tiling.maximizeOnTop === false)
                onToggled: root.app.applyChange("windows", "apply", { tiling: { maximizeOnTop: root.come.tiling && root.come.tiling.maximizeOnTop === false } }, null, qsTr("Maximize on top edge"))
            }
            FieldRow {
                text: qsTr("Snap zone")
                value: qsTr("%1 px").arg(root.come.tiling ? (root.come.tiling.snapZone || 10) : 10)
                Vessel {
                    width: 140
                    value: Math.max(0, Math.min(1, (root.come.tiling ? (Number(root.come.tiling.snapZone) || 10) : 10) / 32))
                    live: false
                    onMoved: v => root.app.applyChange("windows", "apply", { tiling: { snapZone: Math.round(v * 32) } }, null, qsTr("Snap zone: %1 px").arg(Math.round(v * 32)))
                }
            }
        }

        // Row 1 right: Virtual desktops (2 rows + exact spacing matched by Pairs)
        ASection {
            app: root.app; anchorId: "desktops"
            title: qsTr("Virtual desktops")
            FieldRow {
                text: qsTr("Number of desktops")
                Segments {
                    even: true; pad: 10
                    options: ["1", "2", "3", "4", "6"].map(function(n) { return { id: n, label: n }; })
                    current: String(root.come.desktops ? (root.come.desktops.count || 2) : 2)
                    onPicked: id => root.app.applyChange("windows", "apply", { desktops: { count: Number(id) } }, null, root.desktopsText(Number(id)))
                }
            }
            FieldRow {
                text: qsTr("Rows")
                Segments {
                    even: true; pad: 10
                    options: ["1", "2", "3", "4"].map(function(r) { return { id: r, label: r }; })
                    current: String(root.come.desktops ? (root.come.desktops.rows || 1) : 1)
                    onPicked: id => root.app.applyChange("windows", "apply", { desktops: { rows: Number(id) } }, null, root.rowsText(Number(id)))
                }
            }
        }

        // Row 2 left: Hot corners (drawing 176 = 4×48 - 16, buttons INSIDE the frame with 12 px padding)
        ASection {
            app: root.app; anchorId: "corners"
            title: qsTr("Hot corners")
            FieldRow {
                below: Rectangle {
                    width: parent.width
                    height: 176
                    radius: Theme.r(16)
                    color: Theme.creamA(0.05)
                    border.width: 1
                    border.color: Theme.creamA(0.14)

                    Say {
                        anchors.centerIn: parent
                        width: parent.width - 32
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.Wrap
                        quiet: true; size: 12
                        text: qsTr("Action when moving the pointer to each corner")
                    }

                    RoundButton {
                        id: cTL
                        anchors.left: parent.left; anchors.top: parent.top; anchors.margins: 12
                        size: 32; soft: true; on: !!(root.come.corners && root.come.corners.topLeft !== "none")
                        label: root.cornerLabel(root.come.corners ? root.come.corners.topLeft : "none")
                        onClicked: root.openCornerMenu(cTL, "topLeft", root.come.corners ? root.come.corners.topLeft : "none")
                    }
                    RoundButton {
                        id: cTR
                        anchors.right: parent.right; anchors.top: parent.top; anchors.margins: 12
                        size: 32; soft: true; on: !!(root.come.corners && root.come.corners.topRight !== "none")
                        label: root.cornerLabel(root.come.corners ? root.come.corners.topRight : "none")
                        onClicked: root.openCornerMenu(cTR, "topRight", root.come.corners ? root.come.corners.topRight : "none")
                    }
                    RoundButton {
                        id: cBL
                        anchors.left: parent.left; anchors.bottom: parent.bottom; anchors.margins: 12
                        size: 32; soft: true; on: !!(root.come.corners && root.come.corners.bottomLeft !== "none")
                        label: root.cornerLabel(root.come.corners ? root.come.corners.bottomLeft : "none")
                        onClicked: root.openCornerMenu(cBL, "bottomLeft", root.come.corners ? root.come.corners.bottomLeft : "none")
                    }
                    RoundButton {
                        id: cBR
                        anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 12
                        size: 32; soft: true; on: !!(root.come.corners && root.come.corners.bottomRight !== "none")
                        label: root.cornerLabel(root.come.corners ? root.come.corners.bottomRight : "none")
                        onClicked: root.openCornerMenu(cBR, "bottomRight", root.come.corners ? root.come.corners.bottomRight : "none")
                    }
                }
            }
        }

        // Row 2 right: Behavior (4 rows = 192 px, ends at the exact pixel as Hot corners!)
        ASection {
            app: root.app; anchorId: "behavior"
            title: qsTr("Behavior")
            PickRow {
                width: parent.width
                text: qsTr("Window focus")
                value: !root.come.behavior ? qsTr("On click") : root.come.behavior.focusPolicy === "hover" ? qsTr("On hover") : root.come.behavior.focusPolicy === "strictHover" ? qsTr("Under pointer") : qsTr("On click")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("On click"), on: !root.come.behavior || root.come.behavior.focusPolicy === "click", fn: function() { root.app.applyChange("windows", "apply", { behavior: { focusPolicy: "click" } }, null, qsTr("Focus on click")); } },
                    { label: qsTr("On hover"), on: root.come.behavior && root.come.behavior.focusPolicy === "hover", fn: function() { root.app.applyChange("windows", "apply", { behavior: { focusPolicy: "hover" } }, null, qsTr("Focus follows mouse")); } },
                    { label: qsTr("Only the window under the pointer"), on: root.come.behavior && root.come.behavior.focusPolicy === "strictHover", fn: function() { root.app.applyChange("windows", "apply", { behavior: { focusPolicy: "strictHover" } }, null, qsTr("Strict focus")); } }
                ])
            }
            PickRow {
                width: parent.width
                text: qsTr("Titlebar double-click")
                value: !root.come.behavior ? qsTr("Maximize") : root.come.behavior.titlebarDoubleClick === "minimize" ? qsTr("Minimize") : root.come.behavior.titlebarDoubleClick === "lower" ? qsTr("Send to back") : root.come.behavior.titlebarDoubleClick === "none" ? qsTr("Nothing") : qsTr("Maximize")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("Maximize"), on: !root.come.behavior || root.come.behavior.titlebarDoubleClick === "maximize", fn: function() { root.app.applyChange("windows", "apply", { behavior: { titlebarDoubleClick: "maximize" } }, null, qsTr("Double-click: maximize")); } },
                    { label: qsTr("Minimize"), on: root.come.behavior && root.come.behavior.titlebarDoubleClick === "minimize", fn: function() { root.app.applyChange("windows", "apply", { behavior: { titlebarDoubleClick: "minimize" } }, null, qsTr("Double-click: minimize")); } },
                    { label: qsTr("Send to back"), on: root.come.behavior && root.come.behavior.titlebarDoubleClick === "lower", fn: function() { root.app.applyChange("windows", "apply", { behavior: { titlebarDoubleClick: "lower" } }, null, qsTr("Double-click: lower")); } },
                    { label: qsTr("Do nothing"), on: root.come.behavior && root.come.behavior.titlebarDoubleClick === "none", fn: function() { root.app.applyChange("windows", "apply", { behavior: { titlebarDoubleClick: "none" } }, null, qsTr("Double-click: nothing")); } }
                ])
            }
            PickRow {
                width: parent.width
                text: qsTr("When opening a window")
                value: !root.come.behavior ? qsTr("Smart") : root.come.behavior.placement === "centered" ? qsTr("Centered") : root.come.behavior.placement === "maximized" ? qsTr("Maximized") : qsTr("Smart")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("Smart (dodge windows)"), on: !root.come.behavior || root.come.behavior.placement === "smart", fn: function() { root.app.applyChange("windows", "apply", { behavior: { placement: "smart" } }, null, qsTr("Smart placement")); } },
                    { label: qsTr("Centered"), on: root.come.behavior && root.come.behavior.placement === "centered", fn: function() { root.app.applyChange("windows", "apply", { behavior: { placement: "centered" } }, null, qsTr("Centered placement")); } },
                    { label: qsTr("Maximized"), on: root.come.behavior && root.come.behavior.placement === "maximized", fn: function() { root.app.applyChange("windows", "apply", { behavior: { placement: "maximized" } }, null, qsTr("Maximized placement")); } }
                ])
            }
            Toggle {
                width: parent.width
                text: qsTr("Raise on click")
                on: !(root.come.behavior && root.come.behavior.raiseOnClick === false)
                onToggled: root.app.applyChange("windows", "apply", { behavior: { raiseOnClick: root.come.behavior && root.come.behavior.raiseOnClick === false } }, null, qsTr("Raise on click updated"))
            }
        }
    }

    // ==================== PAGE 8: NOTIFICATIONS (Pairs) ====================
    Pairs {
        visible: root.pid === "notifications"
        width: parent.width

        // Row 1 left: Do not disturb (4 rows)
        ASection {
            app: root.app; anchorId: "dnd"
            title: qsTr("Do not disturb")
            Toggle {
                width: parent.width
                text: qsTr("Do not disturb")
                hint: qsTr("Silences all notifications")
                on: !!root.ntf.dnd
                onToggled: {
                    var prev = !!root.ntf.dnd;
                    root.app.applyChange("notifications", "apply", { dnd: !prev }, function() {
                        root.app.be.call("notifications", "apply", { dnd: prev });
                    }, !prev ? qsTr("Do not disturb on") : qsTr("Do not disturb off"));
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Turn on by schedule")
                hint: qsTr("From %1 to %2").arg(root.ntf.scheduleFrom || "22:00").arg(root.ntf.scheduleTo || "08:00")
                on: !!root.ntf.scheduleEnabled
                onToggled: root.app.applyChange("notifications", "apply", { scheduleEnabled: !root.ntf.scheduleEnabled }, null, qsTr("Schedule updated"))
            }
            HoursRow {
                visible: !!root.ntf.scheduleEnabled
                from: root.ntf.scheduleFrom || "22:00"; to: root.ntf.scheduleTo || "08:00"
                onChose: (from, to) => root.app.applyChange("notifications", "apply", { scheduleFrom: from, scheduleTo: to }, null, qsTr("Schedule updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Mute in fullscreen")
                hint: qsTr("While watching videos or playing games")
                on: root.ntf.dndFullscreen !== false
                onToggled: root.app.applyChange("notifications", "apply", { dndFullscreen: root.ntf.dndFullscreen === false }, null, qsTr("Fullscreen mute updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Mute while screen sharing")
                on: root.ntf.dndMirroring !== false
                onToggled: root.app.applyChange("notifications", "apply", { dndMirroring: root.ntf.dndMirroring === false }, null, qsTr("Mute while presenting updated"))
            }
        }

        // Row 1 right: How notifications appear (4 rows)
        ASection {
            title: qsTr("How notifications appear")
            PickRow {
                width: parent.width
                text: qsTr("Position")
                value: root.ntf.position === "topLeft" ? qsTr("Top left") : root.ntf.position === "bottomRight" ? qsTr("Bottom right") : root.ntf.position === "bottomLeft" ? qsTr("Bottom left") : qsTr("Top right")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("Top right"), on: !root.ntf.position || root.ntf.position === "topRight", fn: function() { root.app.applyChange("notifications", "apply", { position: "topRight" }, null, qsTr("Notifications at top right")); } },
                    { label: qsTr("Top left"), on: root.ntf.position === "topLeft", fn: function() { root.app.applyChange("notifications", "apply", { position: "topLeft" }, null, qsTr("Notifications at top left")); } },
                    { label: qsTr("Bottom right"), on: root.ntf.position === "bottomRight", fn: function() { root.app.applyChange("notifications", "apply", { position: "bottomRight" }, null, qsTr("Notifications at bottom right")); } },
                    { label: qsTr("Bottom left"), on: root.ntf.position === "bottomLeft", fn: function() { root.app.applyChange("notifications", "apply", { position: "bottomLeft" }, null, qsTr("Notifications at bottom left")); } }
                ])
            }
            FieldRow {
                text: qsTr("Duration")
                Segments {
                    even: true; pad: 10
                    options: ["3", "5", "8", "12"].map(function(s) { return { id: s, label: qsTr("%1 s").arg(s) }; })
                    current: String(root.ntf.timeoutSec || 5)
                    onPicked: id => root.app.applyChange("notifications", "apply", { timeoutSec: Number(id) }, null, qsTr("Duration: %1 s").arg(id))
                }
            }
            FieldRow {
                text: qsTr("On lock screen")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "hidden", label: qsTr("Hide") },
                        { id: "summary", label: qsTr("Title only") },
                        { id: "full", label: qsTr("Everything") }
                    ]
                    current: root.ntf.showOnLock || "hidden"
                    onPicked: id => root.app.applyChange("notifications", "apply", { showOnLock: id }, null, qsTr("Lock screen updated"))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Notification sounds")
                on: root.ntf.sounds !== false
                onToggled: root.app.applyChange("notifications", "apply", { sounds: root.ntf.sounds === false }, null, qsTr("Sound updated"))
            }
        }

        // Row 2 (full width): Per app with search and 2 columns aligned with the search field
        ASection {
            visible: !!(root.ntf.apps && root.ntf.apps.length)
            whole: true
            app: root.app; anchorId: "apps"
            title: qsTr("By app")
            count: String(root.notifApps.length)
            FieldRow {
                below: TextField {
                    width: parent.width
                    hint: qsTr("Search apps…")
                    icon: "search"
                    onTextChanged: root.notifFilter = text
                }
            }
            Grid {
                x: 10
                width: parent.width - 20
                columns: root.width >= 760 ? 2 : 1
                columnSpacing: 16
                rowSpacing: 0
                Repeater {
                    model: root.notifApps
                    delegate: Item {
                        required property var modelData
                        width: parent.columns > 1 ? Math.floor((parent.width - 16) / 2) : parent.width
                        height: 48
                        Row {
                            anchors.fill: parent
                            spacing: 10
                            AppBadge {
                                anchors.verticalCenter: parent.verticalCenter
                                iconName: modelData.icon || ""
                                label: modelData.name || modelData.id
                                fallbackIcon: ""
                                size: 26
                            }
                            Say {
                                anchors.verticalCenter: parent.verticalCenter
                                width: Math.max(40, parent.width - 26 - 10 - 46 - 10)
                                size: 13.5; strong: 580
                                text: modelData.name || modelData.id
                            }
                            Switch { anchors.verticalCenter: parent.verticalCenter; on: modelData.enabled !== false; activeFocusOnTab: false; Accessible.ignored: true }
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.app.applyChange("notifications", "apply", { app: { id: modelData.id, enabled: modelData.enabled === false } }, null, qsTr("Notifications for %1 updated").arg(modelData.name || modelData.id))
                        }
                    }
                }
            }
        }
    }
}
