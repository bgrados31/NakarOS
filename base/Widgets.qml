// Which widgets are placed in this theme and where. Merges the theme's defaults with the user's changes, saved per theme.
// `nakar desktop widgets` handles saving; changes show up immediately here and the file just confirms them.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var theme
    required property string bin
    property var themes: ({})                    // saved state: {inTheme: {widget: changes}}
    property bool editing: false                // the user is placing them
    property string selected: ""                // the one with its options open
    readonly property string inTheme: theme.source.split("/").pop()
    readonly property string mine: (Quickshell.env("XDG_DATA_HOME") || Quickshell.env("HOME") + "/.local/share") + "/nakar/"

    readonly property var all: {
        if (theme.entry) return []
        const out = theme.widgets.map(w => Object.assign({}, w, {use: normal(w.use)}))
        const own = themes[inTheme] ?? {}
        for (const use in own) {
            const i = out.findIndex(w => w.use === use)
            if (i >= 0) out[i] = Object.assign({}, out[i], own[use]); else out.push(Object.assign({}, own[use], {use: use}))
        }
        return out.filter(w => w.width > 0 && w.height > 0)
    }
    readonly property var list: all.filter(w => w.enabled !== false)
    readonly property var uses: list.map(w => w.use)
    function find(use) { return all.find(w => w.use === use) ?? null }
    function normal(use) { return use.startsWith("widgets/") ? "theme:" + inTheme + "/" + use.slice(8, -4) : use }

    // Changes a widget property in this theme: {enabled, x, y, dx, dy, width, height, above, options}
    function put(use, changes) {
        const de = Object.assign({}, themes[inTheme]), before = de[use] ?? (find(use) ? {} : {enabled: true})
        de[use] = Object.assign({}, before, changes)
        themes = Object.assign({}, themes, {[inTheme]: de})
        Quickshell.execDetached([bin, "desktop", "widgets", "put", inTheme, use, JSON.stringify(changes)])
    }
    // Same without saving, while dragging
    function preview(use, changes) { themes = Object.assign({}, themes, {[inTheme]: Object.assign({}, themes[inTheme], {[use]: Object.assign({}, themes[inTheme]?.[use], changes)})}) }
    function edit(use) { selected = use ?? ""; editing = true }

    // Where its file is: in a folder named after it or standalone
    function url(use) {
        const [kind, rest] = use.split(":"), parts = rest.split("/"), name = parts.pop()
        const dirs = kind === "nakar" ? [Quickshell.shellPath("widgets")] : kind === "common" ? [mine + "widgets"]
            : parts[0] === inTheme ? [theme.source + "/widgets"] : [theme.builtinDir + "/" + parts[0] + "/widgets", mine + "themes/" + parts[0] + "/widgets"]
        for (const d of dirs) for (const f of [d + "/" + name + "/" + name + ".qml", d + "/" + name + ".qml"]) if (exists(f)) return "file://" + f + "?" + theme.revision
        return ""
    }
    // The look this theme gives to a widget it does not own
    function face(use) { const f = theme.data.faces?.[use]; return f ? theme.asset(f) + "?" + theme.revision : "" }
    function exists(path) { probe.path = ""; probe.path = path; return probe.text() !== "" }
    FileView { id: probe; printErrors: false; preload: false; blockAllReads: true }

    // From anchor and offset to screen position, and back. `w` and `h` are the free area, excluding bar and dock.
    function spot(p, w, h) {
        const m = p.margin ?? 24, dx = p.dx ?? 0, dy = p.dy ?? 0, x = p.x ?? "left", y = p.y ?? "top"
        return {x: x === "left" ? m + dx : x === "right" ? w - p.width - m - dx : Math.round((w - p.width) / 2) + dx,
                y: y === "top" ? m + dy : y === "bottom" ? h - p.height - m - dy : Math.round((h - p.height) / 2) + dy}
    }
    function anchor(p, x, y, w, h) {
        const m = p.margin ?? 24, cx = (x + p.width / 2) / w, cy = (y + p.height / 2) / h
        const ax = cx < .36 ? "left" : cx > .64 ? "right" : "center", ay = cy < .36 ? "top" : cy > .64 ? "bottom" : "center"
        return {x: ax, y: ay,
                dx: Math.round(ax === "left" ? x - m : ax === "right" ? w - p.width - m - x : x - Math.round((w - p.width) / 2)),
                dy: Math.round(ay === "top" ? y - m : ay === "bottom" ? h - p.height - m - y : y - Math.round((h - p.height) / 2))}
    }

    FileView {
        id: saved
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar/widgets.json"
        printErrors: false; watchChanges: true; blockLoading: true
        onFileChanged: reload()
        onLoadFailed: error => { if (error === FileViewError.FileNotFound) setText("{\"themes\": {}}\n") }      // must exist before it can be watched
        onLoaded: { try { root.themes = JSON.parse(text()).themes ?? ({}) } catch (e) { if (text().trim()) console.warn("Widgets: widgets.json cannot be read") } }
    }
    function snapshot() { return {theme: inTheme, editing: editing, selected: selected, list: all.map(w => ({use: w.use, on: w.enabled !== false, x: w.x ?? "left", y: w.y ?? "top", dx: w.dx ?? 0, dy: w.dy ?? 0, width: w.width, height: w.height, above: w.above === true, options: w.options ?? {}, up: up[w.use] === true}))} }
    property var up: ({})                       // the ones that have loaded
    function told(use, ok) { up = Object.assign({}, up, {[use]: ok}) }
}
