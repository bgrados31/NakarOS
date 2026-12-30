// A theme is a folder with theme.json. Anything undefined or invalid falls back to the neutral look.
import QtQuick
import QtQml
import Quickshell
import Quickshell.Io

Scope {
    id: root
    readonly property int api: 1
    readonly property var base: ({
        colors: {surface: "#f3f3f3", raised: "#ffffff", text: "#1b1b1b", muted: "#5f5f5f",
                 accent: "#0067c0", onAccent: "#ffffff", line: "#d5d5d5"},
        font: "Noto Sans", radius: 6, // untranslated
        layout: {bar: {edge: "top", size: 0}, dock: {edge: "bottom", size: 48}}
    })
    property var raw: ({})         // root Scope, not Item: an Item's "data" property is its children
    // at night, whatever the theme sets in "dark" wins; choices and schedule are handled by `nakar mode`
    property bool night: false
    readonly property var data: {
        const n = night ? raw.dark : null
        if (!n) return raw
        return Object.assign({}, raw, n, {colors: Object.assign({}, raw.colors, n.colors)})
    }
    readonly property bool hasNight: !!raw.dark
    property string folder: ""
    property string source: ""      // folder of the loaded data
    property string error: ""
    property var fallen: ({})       // theme views that failed to load
    property int revision: 0
    property bool settled: false    // it is known which theme goes: until then nothing is drawn, so that the neutral look does not peek out first
    property bool begun: false      // the first one is here; the windows of the desktop stay from then on, even while changing
    readonly property string name: data.name ?? qsTr("Neutral")
    readonly property var colors: Object.assign({}, base.colors, data.colors)
    readonly property string font: data.font ?? base.font
    readonly property int radius: data.radius ?? base.radius
    // The shape of all windows, with colors already resolved: received by `nakar settings frame`
    readonly property var windows: {
        const w = Object.assign({}, raw.windows, night ? raw.dark?.windows : {}), paint = c => c && !c.startsWith("#") ? String(colors[c]).slice(0, 7) : c
        const out = Object.assign({}, w, {radius: w.radius ?? Math.min(radius, 20)})
        const several = Array.isArray(w.border?.color)
        if (w.border) out.border = {width: w.border.width, color: several ? w.border.color.map(paint) : paint(w.border.color), inactive: paint(w.border.inactive), turn: w.border.turn}
        if (w.title) out.title = Object.assign({}, w.title, {color: paint(w.title.color), inactive: paint(w.title.inactive), text: paint(w.title.text)})
        return out
    }
    readonly property string wallpaper: data.wallpaper ? asset(data.wallpaper) : ""
    // the ones the theme offers to choose from: {id, name, day, night}; without a night version, the same
    readonly property var wallpapers: (raw.wallpapers ?? []).map(w => ({id: w.id, name: text(w.name), day: asset(w.day), night: asset(w.night ?? w.day)}))
    readonly property string builtinDir: Quickshell.shellPath("../themes")
    readonly property string initial: Quickshell.env("NAKAR_THEME_INITIAL") ?? (builtinDir + "/tide")

    function resolve(val) {
        if (!val) return ""
        if (!val.includes("/")) return root.builtinDir + "/" + val
        return val
    }
    function encode(path) {
        if (!path) return ""
        const prefix = root.builtinDir + "/"
        if (path.startsWith(prefix)) {
            const rest = path.slice(prefix.length)
            if (rest && !rest.includes("/")) return rest
        }
        return path
    }

    // The texts of the theme itself, in `languages/es.json` inside its folder, written like ours (docs/languages.md). What it does not
    // bring is looked for among those of NakarOS, and otherwise stays as written, in English
    property var words: ({})
    readonly property var tongues: {
        const out = []
        for (const l of Qt.locale().uiLanguages) {
            const short = l.split("-")[0]
            if (short === "en") break
            for (const c of [l, short]) if (!out.includes(c)) out.push(c)
        }
        return out
    }
    function text(said, note) {
        const own = words[said]
        return (typeof own === "string" ? own : own?.[note ?? ""] ?? own?.[""]) || qsTr(said, note ?? "")      // untranslated
    }
    FileView {
        id: dictionary
        property int turn: 0
        path: root.source && root.tongues[turn] ? root.source + "/languages/" + root.tongues[turn] + ".json" : ""
        blockLoading: true; printErrors: false
        onLoaded: { try { root.words = JSON.parse(text()) } catch (e) { console.warn("Theme: cannot read", path); root.words = {} } }      // untranslated
        onLoadFailed: Qt.callLater(() => { if (turn + 1 < root.tongues.length) turn++ })
    }

    // What the theme remembers from one session to the next: `kept.name`, and `keep("name", value)` to change it. Each theme has its own
    property var kept: ({})
    function keep(key, value) { if (!source) return; kept = Object.assign({}, kept, {[key]: value}); notebook.setText(JSON.stringify(kept) + "\n") }
    FileView {
        id: notebook
        path: root.source ? (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/themes/" + root.source.split("/").pop() + ".json" : ""
        blockLoading: true; printErrors: false; atomicWrites: true
        onPathChanged: root.kept = {}
        onLoaded: { try { root.kept = JSON.parse(text()) ?? {} } catch (e) { root.kept = {} } }
    }

    // The card of the person in this theme, for the apps that show one: `picture`, its emblem, `color` and `portrait`, a square cut from a
    // picture ({picture, x, y, side}, in widths of the picture). It is not kept: the theme says it in each session
    function crest(what) { card.setText(JSON.stringify(Object.assign({}, what, {theme: source.split("/").pop()})) + "\n") }
    FileView { id: card; path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-crest.json"; preload: false; printErrors: false; atomicWrites: true }

    // Drawn for a screen this wide (`design`): on any other, the bar and the dock keep their proportions. A portrait or square
    // screen does not go by its width, which would leave everything tiny, but by its shorter side
    readonly property int design: raw.design ?? 0
    function scaling(screen) {
        if (!design || !(screen?.width > 0)) return 1
        const side = design * 9 / 16
        return Math.max(screen.width / design, .75 * Math.min(1, screen.width / side, screen.height / side))
    }
    function layout(slot) { return Object.assign({}, base.layout[slot], data.layout?.[slot]) }
    function asset(path) { return "file://" + source + "/" + path }
    function view(slot) {
        const own = data.views?.[slot]
        if (own && !fallen[slot]) return asset(own) + "?" + revision
        if (slot === "panels") return ""            // the base draws its own: see PanelsSlot.qml
        return Qt.resolvedUrl("neutral/" + slot[0].toUpperCase() + slot.slice(1) + ".qml")
    }
    readonly property bool hasScene: !!data.views?.scene && !fallen.scene       // it draws something of its own over the wallpaper
    readonly property string entry: data.entry && !fallen.entry ? data.entry : ""   // the theme draws the whole desktop
    readonly property var supports: Array.isArray(raw.supports) ? raw.supports : []
    function supportsPref(key) { return !source || supports.includes(key) }
    readonly property var widgets: entry ? [] : (data.widgets ?? [])
    // The colours of the person's terminal, if the theme gives them: received by `nakar desktop terminal-look`
    readonly property var terminal: raw.terminal ? Object.assign({}, raw.terminal, raw.terminal.image ? {image: String(asset(raw.terminal.image)).replace(/^file:\/\//, "")} : {}) : null
    readonly property string cursor: raw.cursor ? decodeURIComponent(String(asset(raw.cursor)).replace(/^file:\/\//, "")) : ""      // the folder of its pointer: received by `nakar settings theme-cursor`
    // Its sounds, name to file: the ones named as ours take their place, and the others play when its views ask for them
    readonly property var sounds: { const l = {}; for (const k in raw.sounds ?? {}) l[k] = decodeURIComponent(String(asset(raw.sounds[k])).replace(/^file:\/\//, "")); return l }
    readonly property real soundVolume: raw.soundVolume ?? .5
    // Who draws panels and notifications: the theme, if it says so or if its bar expands over windows; otherwise, or if something fails, the base
    readonly property bool ownPanels: Object.keys(fallen).length === 0 && (raw.panels !== undefined ? raw.panels !== false : (!!data.views?.bar && (layout("bar").reach ?? 0) > 0))
    readonly property var drawnPanels: ownPanels && Array.isArray(raw.panels) ? raw.panels : []      // of the newer panels, the ones it also draws
    // A theme that draws only some, in its view `panels` ("draws": ["control", "today", "notices"]): the base keeps drawing the others
    readonly property var draws: Object.keys(fallen).length === 0 && !entry && data.views?.panels ? raw.draws ?? [] : []
    readonly property var canDraw: ["control", "today", "window", "clipboard", "emojis", "capture", "session", "background", "letter", "nook", "project", "terminal", "notices", "alerts", "shots", "recorder"]
    function viewFailed(slot) { fallen = Object.assign({}, fallen, {[slot]: true}) }

    function check(t) {
        if (t.api !== api) return qsTr("Theme uses API %1, but this base uses %2").arg(t.api).arg(api)
        for (const colors of [t.colors, t.dark?.colors]) for (const key in colors ?? {})
            if (!(key in base.colors) || !/^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(colors[key])) return qsTr("Invalid color: %1").arg(key)
        for (const key in t.dark ?? {}) if (!["colors", "wallpaper", "apps", "windows"].includes(key)) return qsTr("This can't change in dark mode: %1").arg(key)
        for (const slot in t.layout ?? {}) {
            const l = Object.assign({}, base.layout[slot], t.layout[slot])
            if (!(slot in base.layout) || !["top", "bottom", "left", "right"].includes(l.edge)
                || !(l.size >= 0 && l.size <= 200) || !((l.reach ?? 0) >= 0 && (l.reach ?? 0) <= 800)) return qsTr("Invalid position: %1").arg(slot)
        }
        for (const slot in t.views ?? {})
            if (!["bar", "dock", "launcher", "switcher", "overview", "capture", "scene", "panels"].includes(slot) || !/^[\w-]+\.qml$/.test(t.views[slot])) return qsTr("Invalid view: %1").arg(slot)
        for (const w of t.widgets ?? [])
            if (!/^((nakar|common):[A-Z]\w*|theme:[\w-]+\/[A-Z]\w*|widgets\/[A-Z]\w*\.qml)$/.test(w.use) || !["left", "center", "right"].includes(w.x ?? "left")
                || !["top", "center", "bottom"].includes(w.y ?? "top") || !(w.width > 0 && w.height > 0)) return qsTr("Invalid widget: %1").arg(w.use)
        for (const use in t.faces ?? {})
            if (!/^((nakar|common):[A-Z]\w*|theme:[\w-]+\/[A-Z]\w*)$/.test(use) || !/^([\w-]+\/)*[\w-]+\.qml$/.test(t.faces[use])) return qsTr("Invalid widget face: %1").arg(use)
        const n = t.mascot
        if (n !== undefined && (typeof n !== "object" || Array.isArray(n) || ![undefined, "soft", "pixel"].includes(n.look) || !/^(theme|coral|pearl|mint|lilac|honey|#[0-9a-f]{6})$/i.test(n.color ?? "theme")
            || n.view !== undefined && !/^[\w-]+\.qml$/.test(n.view) || !Array.isArray(n.figures ?? []) || Object.keys(n.bubble ?? {}).some(k => !["raised", "text", "muted", "accent", "onAccent"].includes(k) || !/^#[0-9a-f]{6}$/i.test(n.bubble[k])) || !Array.isArray(n.without ?? []) || (n.without ?? []).some(x => typeof x !== "string") || (n.figures ?? []).some(f => !/^[\w-]+$/.test(f?.id ?? "") || !f.name)
            || Object.values(n.phrases ?? {}).some(l => !Array.isArray(l) || !l.length || l.some(x => typeof x !== "string")))) return qsTr("Invalid mascot")
        const px = (v, a, b) => v === undefined || (typeof v === "number" && v >= a && v <= b), tint = v => v === undefined || ["accent", "line", "text", "muted"].includes(v) || /^#[0-9a-f]{6}$/i.test(v)
        const veils = v => v === undefined || (Array.isArray(v) && v.length >= 1 && v.length <= 8 && v.every(c => /^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(c)))
        for (const v of [t.windows ?? {}, t.dark?.windows ?? {}]) {
            const r = Array.isArray(v.radius) ? v.radius : [v.radius]
            if (Object.keys(v).some(k => !["radius", "border", "shadow", "title", "buttons", "glass", "glow", "current", "corners"].includes(k)) || ![1, 4].includes(r.length) || r.some(x => !px(x, 0, 40)) || !px(v.shadow, 0, 2) || !px(v.buttons, 0, 15)
                || !px(v.border?.width, 0, 4) || (Array.isArray(v.border?.color) ? !v.border.color.every(tint) || v.border.color.length < 2 || v.border.color.length > 8 : !tint(v.border?.color)) || !tint(v.border?.inactive) || !px(v.border?.turn, 1, 600) || !px(v.title?.height, 34, 56) || !tint(v.title?.color) || !tint(v.title?.inactive) || !tint(v.title?.text) || !!v.title?.color !== !!v.title?.text || ![undefined, "center", "left"].includes(v.title?.align)
                || !px(v.glass?.blur, 1, 15) || !px(v.glass?.noise, 0, 14) || !px(v.glass?.saturation, 0, 200)
                || !px(v.glow?.range, 1, 50) || !veils(v.glow?.colors) || !veils(v.glow?.inactive && [v.glow.inactive]) || !px(v.glow?.inside?.range, 1, 80) || !veils(v.glow?.inside?.colors)
                || v.current && (!v.current.color || !veils([v.current.color]) || !veils(v.current.hot && [v.current.hot]) || !px(v.current.count, 1, 4) || !px(v.current.length, .02, 1) || !px(v.current.swing, 0, 12) || !px(v.current.lap, 2, 600))
                || v.corners && (!v.corners.color || !veils([v.corners.color]) || !px(v.corners.length, 2, 80) || !px(v.corners.width, .5, 6) || !px(v.corners.out, 0, 30))) return qsTr("The window shape is not valid")
        }
        const term = t.terminal, hex = x => /^#[0-9a-f]{6}$/i.test(x)
        if (term !== undefined && (![term.background, term.text, term.cursor ?? term.text].every(hex) || !Array.isArray(term.colors) || term.colors.length !== 16 || !term.colors.every(hex)
            || !px(term.strength, 0, 1) || (term.image !== undefined && !/^([\w-]+\/)*[\w-]+\.(jpg|png|webp)$/.test(term.image)))) return qsTr("The look of the terminal is not valid")
        if (t.sounds !== undefined && (typeof t.sounds !== "object" || Array.isArray(t.sounds) || Object.keys(t.sounds).some(k => !/^[a-z][\w-]*$/.test(k) || !/^([\w-]+\/)*[\w-]+\.(ogg|oga|wav|flac)$/.test(t.sounds[k]))
            || !px(t.soundVolume, 0, 1))) return qsTr("The sounds of the theme are not valid")
        if (t.cursor !== undefined && !/^([\w-]+\/)*[\w-]+$/.test(t.cursor)) return qsTr("The cursor of the theme is not valid")
        for (const w of [t.wallpaper, t.dark?.wallpaper])
            if (w !== undefined && !/^([\w-]+\/)*[\w-]+\.(jpg|png|webp)$/.test(w)) return qsTr("Invalid wallpaper")
        for (const w of t.wallpapers ?? [])
            if (!/^[\w-]+$/.test(w.id ?? "") || !w.name || [w.day, w.night ?? w.day].some(f => !/^([\w-]+\/)*[\w-]+\.(jpg|png|webp|mp4|webm)$/.test(f ?? ""))) return qsTr("Invalid wallpaper: %1").arg(w.name ?? w.id)
        if (t.wallpaperId !== undefined && !(t.wallpapers ?? []).some(w => w.id === t.wallpaperId)) return qsTr("Invalid wallpaper: %1").arg(t.wallpaperId)
        for (const f of t.fonts ?? []) if (!/^([\w-]+\/)*[\w-]+\.(ttf|otf)$/.test(f)) return qsTr("Invalid font: %1").arg(f)
        if (t.entry !== undefined && !/^[\w-]+\.qml$/.test(t.entry)) return qsTr("Invalid entry")
        for (const kind in t.moments ?? {})
            if (["boot", "off"].includes(kind) ? !Array.isArray(t.moments[kind]?.layers) : kind === "menu" ? (typeof t.moments.menu !== "object" || Array.isArray(t.moments.menu)) : !["enter", "reload", "leave"].includes(kind) || !/^[\w-]+\.qml$/.test(t.moments[kind])) return qsTr("Invalid moment: %1").arg(kind)
        if (t.lock !== undefined && (!/^[\w-]+\.qml$/.test(t.lock?.view ?? "") || !Array.isArray(t.lock.choices ?? []) || (t.lock.choices ?? []).some(c => !/^[\w-]+$/.test(c?.id ?? "") || !c.name
            || (c.picture !== undefined && !/^([\w-]+\/)*[\w-]+\.(jpg|png|webp)$/.test(c.picture))))) return qsTr("The lock screen of the theme is not valid")
        if (t.saver !== undefined && !/^[\w-]+\.qml$/.test(t.saver) || t.saverChoices !== undefined && (!Array.isArray(t.saverChoices) || t.saverChoices.some(c => !/^[\w-]+$/.test(c?.id ?? "") || typeof c.name !== "string"
            || (c.picture !== undefined && !/^([\w-]+\/)*[\w-]+\.(jpg|png|webp)$/.test(c.picture))))) return qsTr("The screensaver of the theme is not valid")
        if (t.supports !== undefined && (!Array.isArray(t.supports) || t.supports.some(x => typeof x !== "string"))) return qsTr("Invalid supports list")
        const a = t.apps ?? {}
        const each = Object.assign({}, a.each, t.dark?.apps?.each)
        for (const name in each) if (!/^[a-z][\w-]*$/.test(name) || typeof (each[name]?.colors ?? {}) !== "object") return qsTr("Invalid app color: %1").arg(name)
        for (const colors of [a.colors, t.dark?.apps?.colors, ...Object.values(a.each ?? {}).map(x => x?.colors), ...Object.values(t.dark?.apps?.each ?? {}).map(x => x?.colors)]) for (const key in colors ?? {})
            if (!/^#[0-9a-f]{6}$/i.test(colors[key])) return qsTr("Invalid app color: %1").arg(key)
        if (a.face !== undefined && !["nacre", "tactical"].includes(a.face)) return qsTr("Invalid app layout")
        if (a.shape !== undefined && !["angular", "round"].includes(a.shape)) return qsTr("Invalid shape")
        if (a.mark !== undefined && !/^[MLHVCSQTAZ0-9 .,-]+$/i.test(a.mark)) return qsTr("Invalid emblem")
        if (t.panels !== undefined && typeof t.panels !== "boolean" && !(Array.isArray(t.panels) && t.panels.every(x => typeof x === "string"))) return qsTr("“panels” can only be true, false or a list of panels")
        if (t.draws !== undefined && !(Array.isArray(t.draws) && t.draws.every(x => canDraw.includes(x)))) return qsTr("“draws” can only list panels, “notices”, “alerts”, “shots” and “recorder”")
        if (!!t.views?.panels !== (t.draws ?? []).length > 0) return qsTr("The view “panels” and “draws” go together")
        if (t.design !== undefined && !(t.design >= 800 && t.design <= 7680)) return qsTr("Invalid design width")
        if (t.radius !== undefined && !(t.radius >= 0 && t.radius <= 40)) return qsTr("Invalid radius")
        return ""
    }
    property bool force: false      // picking the same theme again does reload it completely, for anyone developing it
    function apply(text) {
        let next = {}
        error = ""
        if (text) {
            try { next = JSON.parse(text); error = check(next) } catch (e) { error = qsTr("Couldn't read theme.json") }
        } else if (folder) error = qsTr("theme.json not found")
        if (error) { console.warn("Tema:", error); next = {} }
        held = null         // another one was waiting: whoever comes last wins
        // The studio changes a color of the active theme: what is drawn stays and only changes color
        const pieces = t => JSON.stringify([t.views, t.entry, t.widgets, t.fonts, t.layout, t.faces, t.moments, t.saver, t.mascot?.view, t.design, t.draws])
        if (!error && source === folder && raw.api && !force && pieces(raw) === pieces(next)) { raw = next; return }
        if (!error && source && next.api && gate?.(next, folder)) { held = next; return }
        put(next)
    }
    // Whoever covers the screen before one theme replaces another: if it says yes, the new one waits until `release`
    property var gate: null
    property var held: null
    function release() { if (held) put(held) }
    function put(next) {
        held = null
        settled = false
        raw = {}
        fallen = {}
        revision++
        words = {}; dictionary.turn = 0
        source = folder
        if (dictionary.path) dictionary.reload()
        raw = next
        settled = begun = true
    }
    property string wrote: ""       // what we have just written ourselves: hearing it back must not load the theme twice
    function select(path) {
        wrote = encode(path); chosen.setText(wrote)
        open(resolve(path))
    }
    function open(path) {
        const same = folder === path
        if (!same) held = null
        folder = path
        if (!path) apply("")
        else if (same) { force = true; manifest.reload() }
    }

    // fonts bundled with the theme, without needing to install them
    Instantiator {
        model: root.raw.fonts ?? []
        FontLoader { required property string modelData; source: root.asset(modelData) }
    }
    FileView {
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/mode-now"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoaded: root.night = text().trim() === "dark"
    }
    FileView {
        id: chosen
        path: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar/theme"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { const said = text().trim(), ours = said !== "" && said === root.wrote; root.wrote = ""; if (!ours) root.open(root.resolve(said)) }
        onLoadFailed: root.open(root.initial)   // nobody has chosen yet
    }
    FileView {
        id: manifest
        path: root.folder ? root.folder + "/theme.json" : ""
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { root.apply(text()); root.force = false }
        onLoadFailed: {
            if (root.folder && root.folder !== root.initial) {
                console.warn("Theme: cannot find " + root.folder + ", falling back to default") // untranslated
                Qt.callLater(() => root.open(root.initial))   // inside the notification the new load would be lost
            } else if (root.folder) {
                root.apply("")
            }
        }
    }
}
