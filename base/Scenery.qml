// Active wallpaper: one from the theme or the user's own (both with a night version), a user image or video, or the theme's default.
// Also rotates automatically if Settings enables `rotateEnabled` in `appearance.json`.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var theme
    property var prefs: null
    property string chosen: ""
    readonly property var list: theme.wallpapers         // [{id, name, day, night}] with full paths
    // The one picked among those of the theme and, while nobody has picked anything, the one the theme starts with (`wallpaperId`)
    readonly property var own: (chosen.startsWith("theme:") ? list.find(w => w.id === chosen.slice(6)) : null)
        ?? (chosen === "" || chosen.startsWith("theme:") ? list.find(w => w.id === theme.raw.wallpaperId) : null) ?? null
    readonly property string setDir: chosen.startsWith("set:") && /^[a-z0-9-]+$/.test(chosen.slice(4)) ? (Quickshell.env("XDG_DATA_HOME") || Quickshell.env("HOME") + "/.local/share") + "/nakar/wallpapers/" + chosen.slice(4) : ""
    property var pair: null              // the user's own: { day, night }, as file names
    readonly property string paired: { const f = setDir && pair ? String(theme.night && pair.night || pair.day || "") : ""; return /^[\w-][\w.-]*$/.test(f) ? url(setDir + "/" + f) : "" }
    readonly property string path: chosen.startsWith("/") ? chosen : ""
    readonly property string file: own ? (theme.night ? own.night : own.day) : path ? url(path) : paired || theme.wallpaper
    readonly property bool moving: film(file)
    function film(f) { return /\.(mp4|webm|mkv|mov|avi|m4v|wmv|flv|mpe?g|ogv|3gp|ts|gif)$/i.test(f) }
    property string still: ""            // still frame for glass: theme videos have theirs beside them
    property string lastOwn: ""          // last user image, so you can return to it
    property var rotateFiles: []
    property double lastRotateMs: 0
    readonly property string rotateDir: prefs ? prefs.rotateDir : ""
    readonly property bool rotateEnabled: prefs ? prefs.rotateEnabled : false
    readonly property int rotateMinutes: prefs ? prefs.rotateMinutes : 30
    onPathChanged: if (path) lastOwn = path
    onFileChanged: Qt.callLater(refresh)
    onRotateDirChanged: scanRotateDir()
    onRotateEnabledChanged: scheduleRotation()
    onRotateMinutesChanged: scheduleRotation()
    Component.onCompleted: { refresh(); scanRotateDir(); scheduleRotation() }
    // How bright it is (0 to 1). `fog` raises the glass veil when the wallpaper clashes with the mode, for readability.
    readonly property color mean: quantizer.colors[0] ?? (theme.night ? "#101820" : "#e8f0ee")
    readonly property real tone: mean.r * .3 + mean.g * .59 + mean.b * .11
    function fog(veil) { return veil + (.8 - veil) * Math.max(0, Math.min(1, theme.night ? (tone - .25) / .35 : (.72 - tone) / .35)) }
    ColorQuantizer { id: quantizer; source: root.still; depth: 0; rescaleSize: 32 }
    FileView {
        path: root.setDir ? root.setDir + "/wallpaper.json" : ""
        blockLoading: true; printErrors: false
        onPathChanged: root.pair = null
        onLoaded: { try { root.pair = JSON.parse(text()) } catch (e) { root.pair = null } }
        onLoadFailed: root.pair = null
    }
    function url(p) { return "file://" + p.split("/").map(encodeURIComponent).join("/") }
    function set(what) { chosen = what; record.setText(what) }
    function refresh() {
        if (!moving) { still = file; return }
        if (own) { still = file.replace(/\.\w+$/, ".jpg"); return }
        frame.running = false; frame.running = true
    }
    function scanRotateDir() {
        rotateFiles = []
        if (!rotateDir) return
        scanProc.running = false
        scanProc.running = true
    }
    function scheduleRotation() {
        rotateTimer.stop()
        if (!rotateEnabled || theme.entry) return
        const intervalMs = Math.max(1, rotateMinutes) * 60000
        if (lastRotateMs > 0) {
            const elapsed = Date.now() - lastRotateMs
            if (elapsed >= intervalMs) {
                nextWallpaper()
                return
            }
            rotateTimer.interval = Math.max(1000, intervalMs - elapsed)
        } else {
            rotateTimer.interval = intervalMs
        }
        rotateTimer.start()
    }
    function nextWallpaper() {
        lastRotateMs = Date.now()
        rotStamp.setText(String(lastRotateMs))
        if (rotateFiles.length > 0) {
            const idx = rotateFiles.indexOf(chosen)
            set(rotateFiles[(idx + 1 + rotateFiles.length) % rotateFiles.length])
            scheduleRotation()
            return
        }
        if (list.length > 1) {
            const curId = chosen.startsWith("theme:") ? chosen.slice(6) : ""
            const idx = list.findIndex(w => w.id === curId)
            set("theme:" + list[(idx + 1 + list.length) % list.length].id)
        }
        scheduleRotation()
    }
    Timer {
        id: rotateTimer
        interval: Math.max(1, root.rotateMinutes) * 60000
        repeat: false
        onTriggered: root.nextWallpaper()
    }
    FileView {
        id: rotStamp
        path: root.dir + "/rotation-last"
        printErrors: false
        onLoaded: {
            const n = Number(text().trim())
            if (Number.isFinite(n) && n > 0) {
                root.lastRotateMs = n
                root.scheduleRotation()
            }
        }
    }
    Process {
        id: scanProc
        command: [
            "sh", "-c",
            'd="$1"; [ -d "$d" ] || exit 0; find "$d" -maxdepth 1 -type f \\( -iname "*.jpg" -o -iname "*.jpeg" -o -iname "*.png" -o -iname "*.webp" -o -iname "*.avif" -o -iname "*.mp4" -o -iname "*.webm" -o -iname "*.mkv" -o -iname "*.mov" -o -iname "*.gif" \\) | sort',
            "sh", root.rotateDir
        ]
        stdout: StdioCollector {
            onStreamFinished: root.rotateFiles = text.split("\n").map(s => s.trim()).filter(s => s.length > 0)
        }
    }
    readonly property string dir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar"
    readonly property string cached: (Quickshell.env("XDG_CACHE_HOME") || Quickshell.env("HOME") + "/.cache") + "/nakar/background-" + Qt.md5(path) + ".jpg"
    Process {
        id: frame
        command: ["sh", "-c", 'mkdir -p "${2%/*}"; [ -s "$2" ] || ffmpeg -v error -y -i "$1" -frames:v 1 "$2"', "sh", root.path, root.cached]
        onExited: code => { if (code === 0 && root.moving && !root.own) root.still = root.url(root.cached) }
    }
    // Only an existing file can be watched: create it empty before reading if missing.
    Process {
        running: true
        command: ["sh", "-c", 'mkdir -p "$1" && : >>"$1/wallpaper"', "sh", root.dir]
        onExited: record.path = root.dir + "/wallpaper"
    }
    FileView {
        id: record
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.chosen = text().trim()
        onLoadFailed: root.chosen = ""
    }
}
