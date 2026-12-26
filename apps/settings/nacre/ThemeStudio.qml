import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre
import Nakar.Nako
import ".."

// Theme studio: live preview on one side and row-based controls on the other.
// Saves automatically (at most one command every 250 ms, never two at once) and supports undo.
Column {
    id: studio
    property var app: null
    property var store: null
    property string themeId: ""
    property bool slim: false
    property bool low: false
    signal themeChanged()

    width: parent ? parent.width : 600
    spacing: 20

    // Live theme state (reacts instantly before saving)
    property bool loaded: false
    property bool own: false
    property string themePath: ""
    property string themeName: ""
    property string themeFont: "Figtree" // untranslated
    property int themeRadius: 20
    property var lightColors: ({ surface: "#eef8f5", raised: "#ffffff", text: "#07262f", muted: "#41626b", accent: "#ff6b4a", onAccent: "#2b0a02", line: "#d5e0dd" })
    property var darkColors: ({ surface: "#0e1116", raised: "#1c1c1f", text: "#f4f4f5", muted: "#a3a3aa", accent: "#ff7a5c", onAccent: "#17130f", line: "#3d3d42" })
    property string lightWallpaper: ""
    property string darkWallpaper: ""
    property var winCfg: ({ radius: 20, border: { width: 1, color: "line" }, shadow: 1.0, title: { height: 42, align: "left" } })
    property var mascotCfg: ({ look: "soft", color: "theme" })

    property bool previewDark: false
    property bool refineOpen: false
    property bool fontsOpen: false
    property var photoSwatches: []
    property var currentAll: null
    property bool undoPushed: false
    property var undoStack: []
    property var pendingPatch: null
    property bool saving: editProc.running || saveTimer.running
    property real hueValue: 0.04

    readonly property var activeThemePath: app && app.be && app.be.appearance ? String(app.be.appearance.activeTheme || "") : ""
    readonly property bool isActive: themePath !== "" && activeThemePath === themePath
    readonly property var curColors: previewDark ? darkColors : lightColors
    readonly property string curWallpaper: previewDark ? (darkWallpaper || lightWallpaper) : lightWallpaper
    readonly property bool usesIslands: !!(currentAll && currentAll.views && currentAll.views.bar === "Islands.qml")

    readonly property var swatches: [
        "#ff6b4a", "#d94f4f", "#d98a1f", "#2a8f65", "#0d8a8a",
        "#2574d8", "#5b5ce6", "#8c52d6", "#d1477a", "#4c6375"
    ]
    readonly property var colorKeys: [
        { k: "surface", label: qsTr("Background") },
        { k: "raised", label: qsTr("Cards") },
        { k: "text", label: qsTr("Text") },
        { k: "muted", label: qsTr("Muted text") },
        { k: "accent", label: qsTr("Accent") },
        { k: "onAccent", label: qsTr("On accent") },
        { k: "line", label: qsTr("Borders") }
    ]
    readonly property var tints: [
        { id: "theme", label: qsTr("From theme") },
        { id: "coral", label: qsTr("Coral") },
        { id: "pearl", label: qsTr("Pearl") },
        { id: "mint", label: qsTr("Mint") },
        { id: "lilac", label: qsTr("Lilac") },
        { id: "honey", label: qsTr("Honey") }
    ]
    readonly property var fontChoices: {
        var fam = Qt.fontFamilies();
        var seen = {};
        var out = [];
        function add(f) {
            if (!f || seen[f]) return;
            seen[f] = true;
            out.push(f);
        }
        add(themeFont);
        var pref = ["Figtree", "Inter", "Noto Sans", "Ubuntu", "Cantarell", "IBM Plex Sans", "JetBrains Mono", "Barlow", "DejaVu Sans"]; // untranslated
        for (var i = 0; i < pref.length; i++) if (fam.indexOf(pref[i]) >= 0) add(pref[i]);
        for (var j = 0; j < fam.length && out.length < 36; j++) add(fam[j]);
        return out;
    }

    // ── Color and WCAG contrast utilities ──
    function relLum(hex) {
        var c = Qt.color(hex || "#000000");
        function lin(x) { return x <= 0.03928 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4); }
        return 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
    }
    function contrast(a, b) {
        var la = relLum(a), lb = relLum(b);
        return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
    }
    readonly property real textContrast: contrast(curColors.text, curColors.surface)
    readonly property real accentContrast: contrast(curColors.onAccent, curColors.accent)
    readonly property bool lowContrast: textContrast < 4.5 || accentContrast < 4.5

    function hexFromHue(h) {
        var c = Qt.hsla(h, 0.76, 0.54, 1);
        function b(v) { var n = Math.max(0, Math.min(255, Math.round(v * 255))); return (n < 16 ? "0" : "") + n.toString(16); }
        return "#" + b(c.r) + b(c.g) + b(c.b);
    }
    function validHex(s) { return /^#[0-9a-fA-F]{6}$/.test(String(s || "").trim()); }
    function photoLabel(p) { return p ? Format.baseName(p) : qsTr("No wallpaper"); }

    // ── Load theme ──
    onThemeIdChanged: if (themeId) loadTheme()

    function loadTheme() {
        if (!app || !themeId) return;
        loaded = false;
        undoStack = [];
        pendingPatch = null;
        photoSwatches = [];
        readProc.running = false;
        readProc.command = app.nakar("desktop", "themes", "read", themeId);
        readProc.running = true;
    }

    function applyLoaded(d) {
        own = d.own === true;
        themePath = String(d.path || "");
        themeName = String(d.name || themeId);
        themeFont = String(d.font || "Figtree"); // untranslated
        themeRadius = typeof d.radius === "number" ? Math.round(d.radius) : 20;
        if (d.all && typeof d.all === "object") currentAll = d.all;
        var defL = { surface: "#eef8f5", raised: "#ffffff", text: "#07262f", muted: "#41626b", accent: "#ff6b4a", onAccent: "#2b0a02", line: "#d5e0dd" };
        var defD = { surface: "#0e1116", raised: "#1c1c1f", text: "#f4f4f5", muted: "#a3a3aa", accent: "#f2ede6", onAccent: "#17130f", line: "#3d3d42" };
        lightColors = Object.assign({}, defL, d.colors || ({}));
        darkColors = Object.assign({}, defD, d.dark && d.dark.colors ? d.dark.colors : ({}));
        lightWallpaper = String(d.wallpaper || "");
        darkWallpaper = String(d.dark && d.dark.wallpaper ? d.dark.wallpaper : "");
        var w = d.windows || ({});
        var wr = Array.isArray(w.radius) ? Number(w.radius[0]) : (typeof w.radius === "number" ? w.radius : themeRadius);
        winCfg = {
            radius: Math.max(0, Math.min(28, Math.round(wr))),
            border: {
                width: w.border && typeof w.border.width === "number" ? w.border.width : 1,
                color: w.border && w.border.color ? String(w.border.color) : "line"
            },
            shadow: typeof w.shadow === "number" ? w.shadow : 1.0,
            title: {
                height: w.title && typeof w.title.height === "number" ? Math.round(w.title.height) : 42,
                align: w.title && w.title.align === "center" ? "center" : "left"
            }
        };
        var mc = d.mascot || ({});
        mascotCfg = {
            look: mc.look === "pixel" ? "pixel" : "soft",
            color: mc.color ? String(mc.color) : "theme"
        };
        var hc = Qt.color(lightColors.accent || "#ff6b4a");
        if (hc.hslHue >= 0) hueValue = hc.hslHue;
        loaded = true;
    }

    // ── Undo + autosave with debouncing (250 ms, one command at a time) ──
    function snapshot() {
        return {
            font: themeFont,
            radius: themeRadius,
            colors: Object.assign({}, lightColors),
            darkColors: Object.assign({}, darkColors),
            windows: JSON.parse(JSON.stringify(winCfg)),
            mascot: Object.assign({}, mascotCfg)
        };
    }
    function pushUndo() {
        if (undoPushed) return;
        undoPushed = true;
        var next = undoStack.slice();
        next.push(currentAll ? { all: JSON.parse(JSON.stringify(currentAll)) } : { patch: snapshot() });
        if (next.length > 30) next.shift();
        undoStack = next;
    }
    function undo() {
        if (!undoStack.length || !own || !themeId) return;
        saveTimer.stop();
        pendingPatch = null;
        undoPushed = false;
        var next = undoStack.slice();
        var prev = next.pop();
        undoStack = next;
        if (prev.all) {
            queueEdit({ all: prev.all }, true);
        } else if (prev.patch) {
            var p = prev.patch;
            themeFont = p.font;
            themeRadius = p.radius;
            lightColors = p.colors;
            darkColors = p.darkColors;
            winCfg = p.windows;
            mascotCfg = p.mascot;
            queueEdit({
                font: p.font,
                radius: p.radius,
                colors: p.colors,
                dark: { colors: p.darkColors },
                windows: p.windows,
                mascot: p.mascot
            }, true);
        }
    }

    function deepMerge(a, b) {
        var out = Object.assign({}, a);
        for (var k in b) {
            if (b[k] && typeof b[k] === "object" && !Array.isArray(b[k]) && out[k] && typeof out[k] === "object" && !Array.isArray(out[k])) {
                out[k] = deepMerge(out[k], b[k]);
            } else {
                out[k] = b[k];
            }
        }
        return out;
    }
    function queueEdit(patch, immediate) {
        if (!own || !themeId) return;
        pendingPatch = pendingPatch && !patch.all ? deepMerge(pendingPatch, patch) : patch;
        if (immediate) {
            saveTimer.stop();
            flushEdit();
        } else {
            saveTimer.restart();
        }
    }
    function flushEdit() {
        if (editProc.running || !pendingPatch || !app) return;
        var payload = JSON.stringify(pendingPatch);
        pendingPatch = null;
        undoPushed = false;
        editProc.payload = payload;
        editProc.errText = "";
        editProc.command = app.nakar("desktop", "themes", "edit", themeId);
        editProc.stdinEnabled = true;
        editProc.running = true;
    }

    function pickAccent(hex, saveNow) {
        if (!validHex(hex)) return;
        var hc = Qt.color(hex);
        if (hc.hslHue >= 0) hueValue = hc.hslHue;
        if (saveNow !== false) pushUndo();
        paletteProc.running = false;
        paletteProc.command = app.nakar("desktop", "themes", "palette", hex);
        paletteProc.running = true;
        if (saveNow !== false) queueEdit({ accent: hex });
    }
    function setSingleColor(key, hex) {
        if (!validHex(hex)) return;
        pushUndo();
        if (previewDark) {
            var nd = Object.assign({}, darkColors);
            nd[key] = hex;
            darkColors = nd;
            var pd = {}; pd[key] = hex;
            queueEdit({ dark: { colors: pd } });
        } else {
            var nl = Object.assign({}, lightColors);
            nl[key] = hex;
            lightColors = nl;
            var pl = {}; pl[key] = hex;
            queueEdit({ colors: pl });
        }
    }
    function setWindows(nextWin) {
        pushUndo();
        winCfg = nextWin;
        queueEdit({ windows: nextWin });
    }
    function setMascot(patch) {
        pushUndo();
        mascotCfg = Object.assign({}, mascotCfg, patch);
        queueEdit({ mascot: patch });
    }
    function extractFromWallpaper() {
        if (!app || !curWallpaper) return;
        extractProc.running = false;
        extractProc.command = app.nakar("desktop", "themes", "colors", curWallpaper);
        extractProc.running = true;
    }
    function changeWallpaper(isNight) {
        if (!app) return;
        app.chooser.files(Quickshell.env("HOME"), function(paths) {
            if (!paths || !paths.length) return;
            var p = paths[0];
            pushUndo();
            if (isNight) {
                darkWallpaper = p;
                queueEdit({ dark: { wallpaper: p } });
            } else {
                lightWallpaper = p;
                queueEdit({ wallpaper: p });
            }
        }, {
            title: isNight ? qsTr("Choose night wallpaper") : qsTr("Choose day wallpaper"),
            filters: [{ name: qsTr("Pictures"), globs: ["*.jpg", "*.jpeg", "*.png", "*.webp"] }]
        });
    }
    function activate() {
        if (!app || !themePath) return;
        app.applyChange("appearance", "apply", { theme: themePath }, null, qsTr("Theme applied"), function() {
            if (store) store.reload();
            studio.themeChanged();
        });
    }

    Timer { id: saveTimer; interval: 250; repeat: false; onTriggered: studio.flushEdit() }

    Process {
        id: readProc
        property string errText: ""
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var d = JSON.parse(text);
                    if (d.ok) studio.applyLoaded(d);
                } catch (e) {}
            }
        }
        stderr: StdioCollector { onStreamFinished: readProc.errText = text.trim() }
        onExited: code => {
            if (code !== 0 && studio.app) studio.app.toast.show(errText || qsTr("Could not open theme"), true);
        }
    }

    Process {
        id: editProc
        property string payload: ""
        property string errText: ""
        stdinEnabled: true
        onStarted: { write(payload); stdinEnabled = false; }
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var d = JSON.parse(text);
                    if (d.ok && !studio.pendingPatch) studio.applyLoaded(d);
                } catch (e) {}
            }
        }
        stderr: StdioCollector { onStreamFinished: editProc.errText = text.trim() }
        onExited: code => {
            stdinEnabled = true;
            if (code !== 0 && studio.app) {
                studio.app.toast.show(errText || qsTr("Couldn't save the change"), true);
            } else {
                if (studio.store) studio.store.reload();
                studio.themeChanged();
            }
            if (studio.pendingPatch) Qt.callLater(studio.flushEdit);
        }
    }

    Process {
        id: paletteProc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var p = JSON.parse(text);
                    if (p.ok && p.colors) studio.lightColors = Object.assign({}, studio.lightColors, p.colors);
                    if (p.ok && p.dark && p.dark.colors) studio.darkColors = Object.assign({}, studio.darkColors, p.dark.colors);
                } catch (e) {}
            }
        }
    }

    Process {
        id: extractProc
        property string errText: ""
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    var r = JSON.parse(text);
                    if (r.ok && Array.isArray(r.colors)) studio.photoSwatches = r.colors.slice(0, 5);
                } catch (e) {}
            }
        }
        stderr: StdioCollector { onStreamFinished: extractProc.errText = text.trim() }
        onExited: code => {
            if (code !== 0 && studio.app) studio.app.toast.show(errText || qsTr("Could not extract colors from wallpaper"), true);
        }
    }

    // ==================== Cabecera ====================
    PageHeader {
        app: studio.app
        slim: studio.slim
        title: studio.themeName || qsTr("Theme studio")
        subtitle: studio.saving ? qsTr("Saving changes…") : qsTr("Changes are saved automatically")
        extra: [
            RoundButton {
                visible: studio.undoStack.length > 0
                size: 36; soft: true; icon: "undo"
                label: studio.slim ? "" : qsTr("Undo")
                tip: qsTr("Undo last change")
                onClicked: studio.undo()
            },
            RoundButton {
                visible: !studio.isActive && studio.loaded
                size: 36; filled: true; icon: "check"
                label: studio.slim ? qsTr("Use") : qsTr("Use this theme")
                onClicked: studio.activate()
            },
            RoundButton {
                size: 36; soft: true; icon: "back"
                label: studio.slim ? "" : qsTr("Back")
                tip: qsTr("Back to theme")
                onClicked: studio.app.go("themes", studio.themeId, true)
            }
        ]
    }

    // ==================== Pair: fixed preview + controls ====================
    // Main side: large preview fixed while scrolling the controls
    property var scrollView: null
    function findScroll() {
        var it = studio.parent;
        while (it) {
            if (it.contentY !== undefined && it.contentHeight !== undefined) return it;
            it = it.parent;
        }
        return null;
    }
    onParentChanged: scrollView = findScroll()
    Component.onCompleted: {
        scrollView = findScroll();
        if (themeId) loadTheme();
    }

    Duo {
        id: duo
        width: parent.width
        want: 420
        aside: Math.min(460, Math.round(width * 0.46))

        Item {
            id: previewCol
            width: parent ? parent.width : 0
            implicitHeight: prevHead.height + preview.height
            height: implicitHeight
            y: duo.split && studio.scrollView ? Math.max(0, Math.min(Math.max(0, duo.height - height), studio.scrollView.contentY - duo.y)) : 0

            SectionHead {
                id: prevHead
                width: parent.width
                text: qsTr("Preview")
                tools: [
                    Segments {
                        even: true; pad: 10
                        options: [
                            { id: "light", label: qsTr("Light"), icon: "sun" },
                            { id: "dark", label: qsTr("Dark"), icon: "moon" }
                        ]
                        current: studio.previewDark ? "dark" : "light"
                        onPicked: id => studio.previewDark = (id === "dark")
                    }
                ]
            }

            ThemeScene {
                id: preview
                objectName: "edge"
                y: prevHead.height
                width: parent.width
                height: studio.slim ? Math.round(width * 0.64) : Math.round(width * 9 / 16)
                studio: true
                islands: studio.usesIslands
                live: false
                darkMode: studio.previewDark
                liveColors: studio.curColors
                liveFont: studio.themeFont
                liveRadius: studio.themeRadius
                liveWindows: studio.winCfg
                liveMascot: studio.mascotCfg
                back: studio.curWallpaper
            }
        }

        // Right side (or below when narrow): controls in ordered sections
        side: Column {
            width: parent ? parent.width : 0
            spacing: 20

            // ── 1. Color ──
            Section {
                title: qsTr("Color")
                stretch: false

                // 10 muestras cuidadas
                FieldRow {
                    text: qsTr("Primary color")
                    below: Grid {
                        width: parent.width
                        columns: 5
                        columnSpacing: 8; rowSpacing: 8
                        readonly property real sw: Math.floor((width - columnSpacing * 4) / 5)
                        Repeater {
                            model: studio.swatches
                            Rectangle {
                                id: swItem
                                required property string modelData
                                readonly property bool chosen: String(studio.lightColors.accent || "").toLowerCase() === modelData.toLowerCase()
                                width: parent.sw; height: 32; radius: Theme.r(10)
                                color: modelData
                                border { width: chosen || activeFocus ? 2.5 : 1; color: chosen || activeFocus ? Theme.cream : Theme.fade("#000000", 0.16) }
                                activeFocusOnTab: true
                                Accessible.role: Accessible.Button; Accessible.name: modelData
                                Keys.onReturnPressed: studio.pickAccent(modelData)
                                Keys.onSpacePressed: studio.pickAccent(modelData)
                                MouseArea {
                                    anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                                    onClicked: studio.pickAccent(swItem.modelData)
                                }
                            }
                        }
                    }
                }

                // #hex field + hue picker
                FieldRow {
                    text: qsTr("Hue and hex code")
                    Rectangle {
                        width: 102; height: 34; radius: Theme.r(17)
                        color: Theme.creamA(0.08)
                        border { width: hexIn.activeFocus ? 1.5 : 1; color: hexIn.activeFocus ? Theme.red : Theme.lineA(0.14) }
                        HoverHandler { cursorShape: Qt.IBeamCursor }
                        TapHandler { onTapped: hexIn.forceActiveFocus() }
                        TextInput {
                            id: hexIn
                            anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                            verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true; maximumLength: 7
                            text: studio.lightColors.accent || "#ff6b4a"
                            color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                            font { family: Theme.ui; pixelSize: 13; weight: 580 }
                            onEditingFinished: {
                                var v = text.trim();
                                if (studio.validHex(v)) studio.pickAccent(v);
                                else text = studio.lightColors.accent || "#ff6b4a";
                            }
                        }
                    }
                    below: Item {
                        width: parent.width; height: 24
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width; height: 8; radius: Theme.r(4)
                            gradient: Gradient {
                                orientation: Gradient.Horizontal
                                GradientStop { position: 0.00; color: "#ff4d4d" }
                                GradientStop { position: 0.17; color: "#e6b800" }
                                GradientStop { position: 0.33; color: "#33b864" }
                                GradientStop { position: 0.50; color: "#19a8b8" }
                                GradientStop { position: 0.67; color: "#3b6ef5" }
                                GradientStop { position: 0.83; color: "#a64dff" }
                                GradientStop { position: 1.00; color: "#ff4d79" }
                            }
                        }
                        Rectangle {
                            x: Math.max(0, Math.min(parent.width - width, studio.hueValue * (parent.width - width)))
                            anchors.verticalCenter: parent.verticalCenter
                            width: 18; height: 18; radius: Theme.r(9)
                            color: studio.hexFromHue(studio.hueValue)
                            border { width: 2; color: Theme.cream }
                        }
                        MouseArea {
                            anchors.fill: parent; cursorShape: Qt.PointingHandCursor; preventStealing: true
                            function move(x, save) {
                                studio.hueValue = Math.max(0, Math.min(1, x / Math.max(1, width)));
                                studio.pickAccent(studio.hexFromHue(studio.hueValue), save);
                            }
                            onPressed: e => move(e.x, false)
                            onPositionChanged: e => { if (pressed) move(e.x, false); }
                            onReleased: e => move(e.x, true)
                        }
                    }
                }

                // Pick from wallpaper (up to 5 suggestions)
                FieldRow {
                    text: qsTr("Extract from wallpaper")
                    RoundButton {
                        size: 32; soft: true; icon: "wand"
                        enabled: studio.curWallpaper !== ""
                        label: qsTr("Suggest")
                        onClicked: studio.extractFromWallpaper()
                    }
                    below: Row {
                        visible: studio.photoSwatches.length > 0
                        width: parent.width; spacing: 8
                        Repeater {
                            model: studio.photoSwatches
                            Rectangle {
                                id: ps
                                required property string modelData
                                width: Math.floor((parent.width - 32) / 5); height: 30; radius: Theme.r(9)
                                color: modelData
                                border { width: activeFocus ? 2 : 1; color: activeFocus ? Theme.cream : Theme.fade("#000000", 0.18) }
                                activeFocusOnTab: true
                                Keys.onReturnPressed: studio.pickAccent(modelData)
                                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: studio.pickAccent(ps.modelData) }
                            }
                        }
                    }
                }

                // Fine-tune (collapsed): all seven colors one by one + contrast warning < 4.5
                FieldRow {
                    text: qsTr("Fine-tune")
                    hint: studio.previewDark ? qsTr("Dark colors") : qsTr("Light colors")
                    RoundButton {
                        size: 32; soft: true
                        icon: studio.refineOpen ? "up" : "chev"
                        label: studio.refineOpen ? qsTr("Hide") : qsTr("Adjust")
                        onClicked: studio.refineOpen = !studio.refineOpen
                    }
                }

                FieldRow {
                    visible: studio.refineOpen && studio.lowContrast
                    hint: qsTr("Low contrast (%1): some text may be hard to read.").arg(Math.min(studio.textContrast, studio.accentContrast).toFixed(1))
                }

                Repeater {
                    model: studio.refineOpen ? studio.colorKeys : []
                    FieldRow {
                        id: ckRow
                        required property var modelData
                        text: modelData.label
                        Rectangle {
                            width: 24; height: 24; radius: Theme.r(8)
                            anchors.verticalCenter: parent.verticalCenter
                            color: studio.curColors[ckRow.modelData.k] || "#888888"
                            border { width: 1; color: Theme.lineA(0.2) }
                        }
                        Rectangle {
                            width: 96; height: 32; radius: Theme.r(16)
                            color: Theme.creamA(0.08)
                            border { width: cIn.activeFocus ? 1.5 : 1; color: cIn.activeFocus ? Theme.red : Theme.lineA(0.14) }
                            HoverHandler { cursorShape: Qt.IBeamCursor }
                            TapHandler { onTapped: cIn.forceActiveFocus() }
                            TextInput {
                                id: cIn
                                anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                                verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true; maximumLength: 7
                                text: studio.curColors[ckRow.modelData.k] || ""
                                color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
                                font { family: Theme.ui; pixelSize: 12 }
                                onEditingFinished: {
                                    var v = text.trim();
                                    if (studio.validHex(v)) studio.setSingleColor(ckRow.modelData.k, v);
                                    else text = studio.curColors[ckRow.modelData.k] || "";
                                }
                            }
                        }
                    }
                }
            }

            // ── 2. Wallpaper ──
            Section {
                title: qsTr("Background")
                stretch: false

                FieldRow {
                    text: qsTr("Daytime")
                    hint: studio.photoLabel(studio.lightWallpaper)
                    RoundImage {
                        width: 56; height: 34; radius: Theme.r(8); icon: "image"
                        source: studio.lightWallpaper ? Format.url(studio.lightWallpaper) : ""
                    }
                    RoundButton {
                        size: 32; soft: true; icon: "image"; label: qsTr("Change")
                        onClicked: studio.changeWallpaper(false)
                    }
                }

                FieldRow {
                    text: qsTr("Nighttime")
                    hint: studio.photoLabel(studio.darkWallpaper || studio.lightWallpaper)
                    RoundImage {
                        width: 56; height: 34; radius: Theme.r(8); icon: "image"
                        source: (studio.darkWallpaper || studio.lightWallpaper) ? Format.url(studio.darkWallpaper || studio.lightWallpaper) : ""
                    }
                    RoundButton {
                        size: 32; soft: true; icon: "image"; label: qsTr("Change")
                        onClicked: studio.changeWallpaper(true)
                    }
                }
            }

            // ── 3. Font and corners ──
            Section {
                title: qsTr("Font and corners")
                stretch: false

                FieldRow {
                    text: qsTr("Lyrics")
                    value: studio.themeFont
                    RoundButton {
                        size: 32; soft: true
                        icon: studio.fontsOpen ? "up" : "chev"
                        label: studio.fontsOpen ? qsTr("Close") : qsTr("Choose")
                        onClicked: studio.fontsOpen = !studio.fontsOpen
                    }
                    below: ListView {
                        visible: studio.fontsOpen
                        width: parent.width
                        height: visible ? Math.min(200, contentHeight) : 0
                        clip: true; spacing: 4; boundsBehavior: Flickable.StopAtBounds
                        model: studio.fontChoices
                        delegate: Rectangle {
                            id: fRow
                            required property string modelData
                            readonly property bool chosen: studio.themeFont === modelData
                            width: ListView.view.width; height: 36; radius: Theme.r(10)
                            color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.14) : Theme.creamA(fMa.containsMouse ? 0.08 : 0.03)
                            activeFocusOnTab: true
                            Keys.onReturnPressed: { studio.pushUndo(); studio.themeFont = modelData; studio.queueEdit({ font: modelData }); }
                            Text {
                                anchors { left: parent.left; right: parent.right; leftMargin: 12; rightMargin: 12; verticalCenter: parent.verticalCenter }
                                text: fRow.modelData
                                color: fRow.chosen ? Theme.accentText : Theme.cream
                                elide: Text.ElideRight
                                font { family: fRow.modelData; pixelSize: 14; weight: fRow.chosen ? 650 : 500 }
                            }
                            MouseArea {
                                id: fMa
                                anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    studio.pushUndo();
                                    studio.themeFont = fRow.modelData;
                                    studio.queueEdit({ font: fRow.modelData });
                                }
                            }
                        }
                    }
                }

                FieldRow {
                    text: qsTr("Corners")
                    value: qsTr("%1 px").arg(studio.themeRadius)
                    Vessel {
                        width: studio.slim ? 110 : 140
                        live: true
                        value: Math.max(0, Math.min(1, studio.themeRadius / 28))
                        onMoved: v => { studio.themeRadius = Math.round(v * 28); }
                        onReleased: v => {
                            var r = Math.round(v * 28);
                            studio.pushUndo();
                            studio.themeRadius = r;
                            studio.queueEdit({ radius: r });
                        }
                    }
                }
            }

            // ── 4. Windows ──
            Section {
                title: qsTr("Windows")
                stretch: false

                FieldRow {
                    text: qsTr("Corners")
                    value: qsTr("%1 px").arg(studio.winCfg.radius)
                    Vessel {
                        width: studio.slim ? 110 : 140
                        live: false
                        value: Math.max(0, Math.min(1, studio.winCfg.radius / 28))
                        onMoved: v => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.radius = Math.round(v * 28);
                            studio.setWindows(nw);
                        }
                    }
                }

                FieldRow {
                    text: qsTr("Edge")
                    Segments {
                        even: true; pad: 8
                        options: [
                            { id: "0", label: qsTr("None", "short") },
                            { id: "1", label: qsTr("Thin") },
                            { id: "2", label: qsTr("Thick") }
                        ]
                        current: String(studio.winCfg.border.width >= 2 ? 2 : studio.winCfg.border.width > 0 ? 1 : 0)
                        onPicked: id => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.border.width = Number(id);
                            studio.setWindows(nw);
                        }
                    }
                }

                FieldRow {
                    enabled: studio.winCfg.border.width > 0
                    text: qsTr("Border color")
                    Segments {
                        even: true; pad: 8
                        options: [
                            { id: "line", label: qsTr("Line") },
                            { id: "accent", label: qsTr("Accent") }
                        ]
                        current: studio.winCfg.border.color === "accent" ? "accent" : "line"
                        onPicked: id => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.border.color = id;
                            studio.setWindows(nw);
                        }
                    }
                }

                FieldRow {
                    text: qsTr("Shadow")
                    Segments {
                        even: true; pad: 6
                        options: [
                            { id: "0", label: qsTr("None", "short") },
                            { id: "0.5", label: qsTr("Soft") },
                            { id: "1", label: qsTr("Normal") },
                            { id: "1.5", label: qsTr("Strong") }
                        ]
                        current: {
                            var s = studio.winCfg.shadow;
                            return s <= 0.1 ? "0" : s < 0.8 ? "0.5" : s < 1.3 ? "1" : "1.5";
                        }
                        onPicked: id => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.shadow = Number(id);
                            studio.setWindows(nw);
                        }
                    }
                }

                FieldRow {
                    text: qsTr("Title")
                    Segments {
                        even: true; pad: 8
                        options: [
                            { id: "left", label: qsTr("Left") },
                            { id: "center", label: qsTr("Centered", "title") }
                        ]
                        current: studio.winCfg.title.align === "center" ? "center" : "left"
                        onPicked: id => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.title.align = id;
                            studio.setWindows(nw);
                        }
                    }
                }

                FieldRow {
                    text: qsTr("Title bar height")
                    value: qsTr("%1 px").arg(studio.winCfg.title.height)
                    Vessel {
                        width: studio.slim ? 110 : 140
                        live: false
                        value: Math.max(0, Math.min(1, (studio.winCfg.title.height - 34) / (56 - 34)))
                        onMoved: v => {
                            var nw = JSON.parse(JSON.stringify(studio.winCfg));
                            nw.title.height = Math.round(34 + v * (56 - 34));
                            studio.setWindows(nw);
                        }
                    }
                }
            }

            // ── 5. Nako ──
            Section {
                title: "Nako" // untranslated
                stretch: false

                FieldRow {
                    text: qsTr("Style")
                    Segments {
                        even: true; pad: 8
                        options: [
                            { id: "soft", label: qsTr("Soft") },
                            { id: "pixel", label: qsTr("Pixel") }
                        ]
                        current: studio.mascotCfg.look === "pixel" ? "pixel" : "soft"
                        onPicked: id => studio.setMascot({ look: id })
                    }
                }

                FieldRow {
                    text: qsTr("Color")
                    below: Grid {
                        width: parent.width
                        columns: width >= 300 ? 3 : 2
                        columnSpacing: 8; rowSpacing: 8
                        readonly property real cellW: Math.floor((width - columnSpacing * (columns - 1)) / columns)
                        Repeater {
                            model: studio.tints
                            Rectangle {
                                id: shC
                                required property var modelData
                                readonly property bool chosen: studio.mascotCfg.color === modelData.id
                                width: parent.cellW; height: 78; radius: Theme.r(14)
                                color: chosen ? Theme.fade(Theme.red, Theme.dark ? 0.22 : 0.13) : Theme.creamA(shM.containsMouse ? 0.08 : 0.04)
                                border { width: chosen || activeFocus ? 2 : 1; color: chosen || activeFocus ? Theme.red : Theme.lineA(0.14) }
                                activeFocusOnTab: true
                                Keys.onReturnPressed: studio.setMascot({ color: modelData.id })
                                Keys.onSpacePressed: studio.setMascot({ color: modelData.id })
                                Column {
                                    anchors.centerIn: parent; width: parent.width - 10; spacing: 3
                                    Item {
                                        anchors.horizontalCenter: parent.horizontalCenter; width: 46; height: 40
                                        Nako {
                                            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 2 }
                                            size: 35; still: true; live: false; shadow: false; look: studio.mascotCfg.look
                                            tone: Colors.tone(shC.modelData.id, studio.curColors.accent); shine: Colors.shine(tone)
                                        }
                                    }
                                    Say {
                                        width: parent.width; horizontalAlignment: Text.AlignHCenter
                                        size: 11.5; strong: shC.chosen ? 700 : 550
                                        color: shC.chosen ? Theme.accentText : Theme.cream
                                        text: shC.modelData.label
                                    }
                                }
                                MouseArea {
                                    id: shM
                                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                    onClicked: studio.setMascot({ color: shC.modelData.id })
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
