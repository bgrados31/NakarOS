// Live preferences written by Settings (`desktop.json`, `appearance.json`, `notifications.json`, `level`, `kdeglobals`).
// One watched FileView per file, no polling, and safe defaults if missing or malformed.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    readonly property string cfgDir: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/nakar"
    readonly property string cfgRoot: Quickshell.env("XDG_CONFIG_HOME") || (Quickshell.env("HOME") + "/.config")
    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/nakar"

    // ── exact defaults per `rust/settings/src/{desktop,appearance,notifications}.rs` ──
    readonly property var defaultBar: ({
        visible: true,
        edge: "top",
        size: 50,
        autoHide: false,
        blend: true,             // with a window that fills the screen, it takes its color
        zones: { left: "window", center: "today", right: "control" }
    })
    readonly property var defaultDock: ({
        visible: true,
        edge: "bottom",
        size: 78,
        autoHide: false,
        yields: true,            // with a window that fills the screen, it leaves it all the room
        showRunning: true,
        magnify: false
    })
    readonly property var defaultDesktop: ({
        clickAction: "menu",
        showIcons: false,
        wheelSwitchDesktop: true
    })
    readonly property var defaultAppearance: ({
        fontSize: 10,
        fontScale: 1.0,
        transparency: true,
        rotateEnabled: false,
        rotateMinutes: 30,
        rotateDir: ""
    })
    readonly property var defaultNotifications: ({
        dnd: false,
        scheduleEnabled: false,
        scheduleFrom: "22:00",
        scheduleTo: "08:00",
        dndFullscreen: true,
        dndMirroring: true,
        position: "topRight",
        timeoutSec: 5,
        showOnLock: "hidden",
        sounds: true,
        appRules: ({})
    })

    // ── reactive state exposed by the contract (`nakar.prefs`) ──
    property var bar: defaultBar
    property var dock: defaultDock
    property var desktop: defaultDesktop
    property var appearance: defaultAppearance
    property var notifications: defaultNotifications

    property string level: "auto"          // "auto" | "complete" | "balanced" | "light"
    property real animationFactor: 1.0     // from kdeglobals [KDE] AnimationDurationFactor (0 = no animations)
    readonly property bool animations: animationFactor > 0.01
    readonly property real fontScale: Number(appearance.fontScale) || 1.0
    readonly property int fontSize: Number(appearance.fontSize) || 10
    readonly property bool transparency: appearance.transparency !== false
    readonly property bool rotateEnabled: appearance.rotateEnabled === true
    readonly property int rotateMinutes: Math.max(1, Number(appearance.rotateMinutes) || 30)
    readonly property string rotateDir: String(appearance.rotateDir || "")

    // Flags indicating whether the desktop file exists with valid values (to distinguish theme vs preference)
    property bool hasDesktopPrefs: false

    function clampNum(v, lo, hi, def) {
        const n = Number(v)
        return Number.isFinite(n) ? Math.max(lo, Math.min(hi, n)) : def
    }

    function parseDesktop(txt) {
        let obj = null
        try { obj = JSON.parse(txt) } catch (e) { obj = null }
        if (!obj || typeof obj !== "object" || Array.isArray(obj)) {
            hasDesktopPrefs = false
            bar = defaultBar
            dock = defaultDock
            desktop = defaultDesktop
            return
        }
        hasDesktopPrefs = true
        const b = obj.bar && typeof obj.bar === "object" ? obj.bar : {}
        const bz = b.zones && typeof b.zones === "object" ? b.zones : {}
        const validZone = (v, def) => ["window", "today", "control", "start", "clipboard", "capture", "nothing"].includes(v) ? v : def
        bar = {
            visible: typeof b.visible === "boolean" ? b.visible : defaultBar.visible,
            edge: ["top", "bottom"].includes(b.edge) ? b.edge : defaultBar.edge,
            size: Math.round(clampNum(b.size, 34, 72, defaultBar.size)),
            autoHide: typeof b.autoHide === "boolean" ? b.autoHide : defaultBar.autoHide,
            blend: b.blend !== false,
            zones: {
                left: validZone(bz.left, defaultBar.zones.left),
                center: validZone(bz.center, defaultBar.zones.center),
                right: validZone(bz.right, defaultBar.zones.right)
            }
        }
        const d = obj.dock && typeof obj.dock === "object" ? obj.dock : {}
        dock = {
            visible: typeof d.visible === "boolean" ? d.visible : defaultDock.visible,
            edge: ["bottom", "left", "right"].includes(d.edge) ? d.edge : defaultDock.edge,
            size: Math.round(clampNum(d.size, 48, 104, defaultDock.size)),
            autoHide: typeof d.autoHide === "boolean" ? d.autoHide : defaultDock.autoHide,
            yields: d.yields !== false,
            showRunning: typeof d.showRunning === "boolean" ? d.showRunning : defaultDock.showRunning,
            magnify: typeof d.magnify === "boolean" ? d.magnify : defaultDock.magnify
        }
        const dk = obj.desktop && typeof obj.desktop === "object" ? obj.desktop : {}
        desktop = {
            clickAction: ["menu", "launcher", "none"].includes(dk.clickAction) ? dk.clickAction : defaultDesktop.clickAction,
            showIcons: typeof dk.showIcons === "boolean" ? dk.showIcons : defaultDesktop.showIcons,
            wheelSwitchDesktop: typeof dk.wheelSwitchDesktop === "boolean" ? dk.wheelSwitchDesktop : defaultDesktop.wheelSwitchDesktop
        }
    }

    function parseAppearance(txt) {
        let obj = null
        try { obj = JSON.parse(txt) } catch (e) { obj = null }
        if (!obj || typeof obj !== "object" || Array.isArray(obj)) {
            appearance = defaultAppearance
            return
        }
        const fsz = Math.round(clampNum(obj.fontSize, 8, 20, defaultAppearance.fontSize))
        const fsc = clampNum(obj.fontScale, 0.8, 1.6, Math.round((fsz / 10.0) * 100) / 100)
        appearance = {
            fontSize: fsz,
            fontScale: fsc,
            transparency: typeof obj.transparency === "boolean" ? obj.transparency : defaultAppearance.transparency,
            rotateEnabled: typeof obj.rotateEnabled === "boolean" ? obj.rotateEnabled : defaultAppearance.rotateEnabled,
            rotateMinutes: Math.round(clampNum(obj.rotateMinutes, 1, 1440, defaultAppearance.rotateMinutes)),
            rotateDir: typeof obj.rotateDir === "string" ? obj.rotateDir.trim() : ""
        }
    }

    function validHHMM(s) {
        return typeof s === "string" && /^\d{2}:\d{2}$/.test(s) && s.slice(0, 2) < "24" && s.slice(3, 5) < "60"
    }

    function parseNotifications(txt) {
        let obj = null
        try { obj = JSON.parse(txt) } catch (e) { obj = null }
        if (!obj || typeof obj !== "object" || Array.isArray(obj)) {
            notifications = defaultNotifications
            return
        }
        notifications = {
            dnd: typeof obj.dnd === "boolean" ? obj.dnd : defaultNotifications.dnd,
            scheduleEnabled: typeof obj.scheduleEnabled === "boolean" ? obj.scheduleEnabled : defaultNotifications.scheduleEnabled,
            scheduleFrom: validHHMM(obj.scheduleFrom) ? obj.scheduleFrom : defaultNotifications.scheduleFrom,
            scheduleTo: validHHMM(obj.scheduleTo) ? obj.scheduleTo : defaultNotifications.scheduleTo,
            dndFullscreen: typeof obj.dndFullscreen === "boolean" ? obj.dndFullscreen : defaultNotifications.dndFullscreen,
            dndMirroring: typeof obj.dndMirroring === "boolean" ? obj.dndMirroring : defaultNotifications.dndMirroring,
            position: ["topLeft", "topRight", "topCenter", "bottomRight", "bottomLeft"].includes(obj.position) ? obj.position : defaultNotifications.position,
            timeoutSec: Math.round(clampNum(obj.timeoutSec, 2, 20, defaultNotifications.timeoutSec)),
            showOnLock: ["full", "hidden", "off"].includes(obj.showOnLock) ? obj.showOnLock : defaultNotifications.showOnLock,
            sounds: typeof obj.sounds === "boolean" ? obj.sounds : defaultNotifications.sounds,
            appRules: obj.appRules && typeof obj.appRules === "object" && !Array.isArray(obj.appRules) ? obj.appRules : ({})
        }
    }

    function parseLevel(txt) {
        const s = String(txt || "").trim()
        level = ["complete", "balanced", "light"].includes(s) ? s : "auto"
    }

    function parseKdeglobals(txt) {
        let inKde = false
        let found = 1.0
        for (const rawLine of String(txt || "").split("\n")) {
            const line = rawLine.trim()
            if (line.startsWith("[") && line.endsWith("]")) {
                inKde = line === "[KDE]"
                continue
            }
            if (inKde && line.startsWith("AnimationDurationFactor=")) {
                const n = Number(line.slice("AnimationDurationFactor=".length).trim())
                if (Number.isFinite(n)) found = Math.max(0, Math.min(2, n))
                break
            }
        }
        animationFactor = found
    }

    function snapshot() {
        return {
            bar: bar,
            dock: dock,
            desktop: desktop,
            appearance: appearance,
            notifications: notifications,
            level: level,
            animationFactor: animationFactor,
            animations: animations
        }
    }

    // QFileSystemWatcher only watches existing files: create missing folders and empty files once at startup.
    Process {
        running: true
        command: [
            "sh", "-c",
            'mkdir -p "$1" "$2" "$3"; for f in "$1/desktop.json" "$1/appearance.json" "$1/notifications.json" "$2/level" "$3/kdeglobals"; do [ -e "$f" ] || : >"$f"; done',
            "sh", root.cfgDir, root.stateDir, root.cfgRoot
        ]
        onExited: {
            desktopView.path = root.cfgDir + "/desktop.json"
            appearanceView.path = root.cfgDir + "/appearance.json"
            notifView.path = root.cfgDir + "/notifications.json"
            levelView.path = root.stateDir + "/level"
            kdeView.path = root.cfgRoot + "/kdeglobals"
        }
    }

    FileView {
        id: desktopView
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.parseDesktop(text())
        onLoadFailed: root.parseDesktop("")
    }
    FileView {
        id: appearanceView
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.parseAppearance(text())
        onLoadFailed: root.parseAppearance("")
    }
    FileView {
        id: notifView
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.parseNotifications(text())
        onLoadFailed: root.parseNotifications("")
    }
    FileView {
        id: levelView
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.parseLevel(text())
        onLoadFailed: root.parseLevel("")
    }
    FileView {
        id: kdeView
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: root.parseKdeglobals(text())
        onLoadFailed: root.parseKdeglobals("")
    }
}
