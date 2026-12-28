pragma Singleton
// Colors, fonts, and shapes for apps. They come from the active theme (theme.json) and change with it.
// Anything the theme does not specify in "apps" is derived from its general colors.
import QtQuick
import QtQml
import Quickshell
import Quickshell.Io
import "Format.js" as Format

Singleton {
    id: root
    property var raw: ({})
    property bool ready: false           // the theme is now known
    property string folder: ""
    // day or night: what the theme changes at night is in its "dark"
    property string mode: Quickshell.env("NAKAR_MODE") || "light"
    readonly property var data: {
        const n = mode === "dark" ? raw.dark : null;
        if (!n) return raw;
        return Object.assign({}, raw, n, {colors: Object.assign({}, raw.colors, n.colors),
            apps: Object.assign({}, raw.apps, n.apps, {colors: Object.assign({}, raw.apps?.colors, n.apps?.colors)})});
    }
    readonly property var general: Object.assign({surface: "#f3f3f3", raised: "#ffffff", text: "#1b1b1b", muted: "#5f5f5f",
                                                  accent: "#0067c0", onAccent: "#ffffff", line: "#d5d5d5"}, data.colors)
    readonly property var apps: data.apps ?? ({})
    // a theme can give one app its own colors: `apps.each`, by the name of its folder
    readonly property string app: Quickshell.shellDir.split("/").pop()
    readonly property var own: Object.assign({}, apps.colors, apps.each?.[app]?.colors)
    function pick(key, fallback) { return own[key] ?? fallback }
    function mix(a, b, k) { a = Qt.color(a); b = Qt.color(b); return Qt.rgba(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, 1) }
    function fade(c, a) { c = Qt.color(c); return Qt.rgba(c.r, c.g, c.b, a) }
    readonly property bool dark: { const c = Qt.color(nav); return c.r * 0.3 + c.g * 0.59 + c.b * 0.11 < 0.5 }

    // backgrounds, from deepest to highest
    readonly property color nav: pick("nav", general.surface)
    readonly property color ink: pick("ink", mix(nav, general.text, 0.04))
    readonly property color panel: pick("panel", general.raised)
    readonly property color tile: pick("tile", mix(nav, general.text, 0.12))
    readonly property color tileLow: pick("tileLow", mix(nav, general.text, 0.07))
    readonly property color edge: pick("edge", mix(nav, general.text, 0.25))
    readonly property color pageTop: pick("pageTop", nav)
    readonly property color pageLow: pick("pageLow", mix(nav, general.accent, 0.1))
    readonly property color section: pick("section", mix(nav, general.accent, 0.08))
    // text
    readonly property color cream: pick("cream", general.text)
    readonly property color white: pick("white", mix(cream, dark ? "#ffffff" : "#000000", 0.6))
    readonly property color muted: pick("muted", general.muted)
    // accents
    readonly property color red: pick("red", general.accent)
    readonly property color redText: pick("onRed", general.onAccent)
    readonly property color teal: pick("teal", general.accent)
    readonly property color gold: pick("gold", mix(general.accent, general.text, 0.25))
    readonly property color violet: pick("violet", mix(general.accent, general.muted, 0.35))
    readonly property color soundHigh: pick("soundHigh", mix(nav, violet, 0.35))     // sound cards
    readonly property color soundLow: pick("soundLow", mix(nav, violet, 0.18))
    // accent text: darker or lighter than on a button, so it stays readable on the surface
    readonly property color accentText: pick("accentText", dark ? mix(red, "#ffffff", 0.2) : mix(red, "#000000", 0.32))
    // window background highlights
    readonly property var gleam: [pick("gleamA", mix(nav, general.accent, 0.5)), pick("gleamB", mix(nav, "#2fb9b5", 0.6)), pick("gleamC", mix(nav, "#c7b5ff", 0.7))]
    readonly property color danger: pick("danger", dark ? "#ff6b6b" : "#c42b1c")
    function creamA(a) { return fade(cream, a) }
    function navA(a) { return fade(own.veil ?? nav, a) }        // veil over an image
    function lineA(a) { return fade(dark ? "#ffffff" : cream, a) }  // thin lines

    readonly property string ui: apps.font ?? data.font ?? "Noto Sans" // untranslated
    readonly property string display: apps.fontTitle ?? ui
    readonly property string cond: apps.fontNarrow ?? ui
    readonly property bool angular: apps.shape === "angular"        // diamonds and cut corners; otherwise rounded
    // which layout apps use: "tactical", cuts and plates, or "nacre", NakarOS's default
    readonly property string face: apps.face ?? (angular ? "tactical" : "nacre")
    readonly property bool plain: level === "light"                // no glass or motion
    property string level: Quickshell.env("NAKAR_LEVEL") || ""
    // Common notices are uppercase in angular themes. In the others, sentence case.
    function phrase(t) {
        if (angular || !t || t !== t.toUpperCase() || t === t.toLowerCase()) return t;
        const keys = {nakaros: "NakarOS", usb: "USB", pdf: "PDF", ok: "OK"};
        return t.toLowerCase().replace(/(^|[.:?!]\s+|«)([a-záéíóúüñ])/g, (m, a, b) => a + b.toUpperCase())
            .replace(/\b(ctrl|esc|supr|nakaros|satty|usb|pdf|ok)\b/gi, w => keys[w.toLowerCase()] || w[0].toUpperCase() + w.slice(1))
            .replace(/\+([a-z])\b/g, (m, k) => "+" + k.toUpperCase());
    }
    readonly property real radius: angular ? 0 : Math.min(data.radius ?? 6, 14)
    // the corners of a piece, which angular themes do not round
    function r(n) { return angular ? 0 : n }
    // The NakarOS grid (docs/design-rules.md). `rim`: the single margin between the edge and everything else and between islands.
    // `under`: where content starts below the bar. `gutter`: space between two cards. AppWindow narrows it in small windows.
    property int rim: 16
    readonly property int under: angular ? 40 + rim : 2 * rim + 44
    readonly property int gutter: 12
    readonly property string mark: apps.mark ?? "M4 3 H9 C9 9 11 13 15 17 V3 H20 V21 H15 C15 15 13 11 9 7 V21 H4 Z"

    // none chosen yet, use the default
    readonly property string builtinDir: decodeURIComponent(Qt.resolvedUrl("../../../themes").toString().replace("file://", ""))
    readonly property string factory: builtinDir + "/tide"
    function resolveFolder(val) {
        if (!val) return ""
        return val.includes("/") ? val : builtinDir + "/" + val
    }
    readonly property string override: Quickshell.env("NAKAR_THEME") ?? ""
    // Asked for right away: with `blockLoading` alone it comes a moment later, and a window that draws before that starts with the wrong colors
    Component.onCompleted: { for (const f of [chosen, facts, daytime, power]) if (f.path) f.text() }
    FileView {
        id: chosen
        path: root.override ? "" : (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/theme"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: { root.folder = root.resolveFolder(text().trim()); if (!root.folder) root.ready = true; }
        onLoadFailed: root.folder = root.factory
    }
    FileView {
        id: facts
        path: { const f = root.override || root.folder; return f ? f + "/theme.json" : "" }
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: { try { root.raw = JSON.parse(text()) } catch (e) { root.raw = ({}) } root.ready = true }
        onLoadFailed: {
            if (!root.override && root.folder && root.folder !== root.factory) root.folder = root.factory
            else { root.raw = ({}); root.ready = true }
        }
    }
    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar"
    FileView {
        id: daytime
        path: Quickshell.env("NAKAR_MODE") ? "" : root.stateDir + "/mode-now"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: root.mode = text().trim() === "dark" ? "dark" : "light"
    }
    FileView {
        id: power
        path: Quickshell.env("NAKAR_LEVEL") ? "" : root.stateDir + "/level-now"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: root.level = text().trim()
    }
    // what the desktop says of the person's card in this theme: { picture, color, portrait: { picture, x, y, side } }, each one optional
    property var card: ({})
    readonly property var crest: card.theme && card.theme === (override || folder).split("/").pop() ? card : ({})
    FileView {
        path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-crest.json"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { root.card = JSON.parse(text()) } catch (e) { root.card = {} } }
    }
    // the screens whose bar carries the title and the buttons of the window that fills them: there, an app does not draw its own (AppWindow, `carried`)
    property var carrying: []
    FileView {
        path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-bar.json"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: { try { root.carrying = JSON.parse(text()) } catch (e) { root.carrying = [] } }
        onLoadFailed: root.carrying = []
    }
    // fonts bundled with the theme, without needing to install them
    Instantiator {
        model: root.raw.fonts ?? []
        FontLoader { required property string modelData; source: Format.url((root.override || root.folder) + "/" + modelData) }
    }
}
