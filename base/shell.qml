// NakarOS base. Behavior lives here; appearance comes from views (neutral/ or a theme's).
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts as Parts

ShellRoot {
    id: root

    // Contract v1: the only thing a view receives. Do not remove or rename anything without bumping theme.api.
    readonly property QtObject nakar: QtObject {
        readonly property alias theme: theme
        readonly property alias prefs: prefs                // live preferences written by settings (no polling)
        readonly property alias widgets: widgets            // the ones placed in this theme: list, put, edit…
        readonly property alias windows: windows
        readonly property alias desktops: desktops
        readonly property alias closings: closings          // the windows that close, and the programs that fall
        readonly property alias apps: apps
        readonly property alias clock: clock
        readonly property alias system: system
        readonly property alias trash: trash                // count, folder, open, empty
        readonly property alias spareCard: device.spare  // there is a powerful graphics card programs can ask for
        readonly property alias quality: device.quality     // "complete", "balanced", or "light"
        readonly property alias lightChosen: device.lightChosen
        readonly property alias effort: effort              // resting: hold decorative motion (saver, low battery, nobody there, covered)
        readonly property alias notices: notices            // notices: list, fresh, dismiss, act…
        readonly property alias alarms: alarms              // Clock's items: upcoming, timers, reminders
        readonly property alias alerts: alerts              // what happens to the computer, for a theme that announces it itself
        readonly property alias agenda: agenda              // events with reminders, and public holidays
        readonly property alias sky: sky                    // current weather: now, icon, word, find, choose
        readonly property alias orders: orders              // run natural-language requests: ask(text, cb)
        readonly property alias mascot: mascot              // Nako: come, home, say, ask, nest
        readonly property alias moments: moments             // what fills the screen when entering, loading and leaving
        readonly property alias saver: saver                // what the theme shows while nobody is there: on, always, wait, light, set, start
        readonly property alias service: service
        readonly property alias tour: tour                  // the tour: start, stop, slots
        readonly property alias wallpaper: scenery          // the active wallpaper and the ones available to pick
        readonly property alias mode: mode                  // light, dark, or by time of day
        readonly property alias projection: projection      // sharing the picture with another screen: mode, others, choose…
        readonly property alias terminal: terminal          // a small terminal to draw: lines, run, stop, complete…
        readonly property alias finder: finder              // launcher search: text, results, open…
        readonly property alias appSound: appSound          // the sound of each app: playing, volume, muted
        readonly property alias sound: themeSounds          // the sounds the theme brings: play("click"), on, volume
        readonly property var versions: mascot.versions     // NakarOS itself: current, now (what there is to install)
        readonly property alias captureApi: captureCtrl     // screenshots, recording, and corner thumbnail
        property bool panelOpen: false                      // a panel is open
        property var fillings: ({})                          // by screen: the window that fills it and the color of its upper edge, {uuid, color}, or null
        property string panel: ""                           // which one: "control", "today", "window", "clipboard", "emojis", "capture", "session", "background", "letter", "nook", "project", "terminal"
        onPanelChanged: panelOpen = panel !== ""
        onPanelOpenChanged: if (!panelOpen) panel = ""; else if (!panel) panel = "control"
        property string panelPage: ""                       // what to open it to: "wifi", "bluetooth", "sound", "screen" in control; "shutdown", "reboot"… in session; "write", "list" in letters; "beach", "showcase" in nook
        property string aside: ""                           // one this theme does not know, though it draws its own: the base draws it and its views do not hear of it
        function show(name, page) {
            launcherOpen = false; switcherOpen = false; overviewOpen = false
            if (name === "project" && theme.ownPanels && !theme.drawnPanels.includes(name)) { panel = ""; aside = aside ? "" : name; return }
            aside = ""
            panelPage = page ?? ""; panel = panel === name && !page ? "" : name
        }
        // Panels that open inside the bar's own window, which does not reach the whole screen
        readonly property bool inBar: panel !== "" && theme.ownPanels && !theme.draws.includes(panel) && (theme.drawnPanels.includes(panel) || !["letter", "nook"].includes(panel))
        // A press on the bar, the dock or the wallpaper: what was open and is not under it closes
        function pressed(where, view, at) {
            if (where === "dock" && inBar && theme.layout("bar").size > 0) panel = ""
            const n = mascot.nest, own = where === "bar" && mascot.hosted && n && view && n.Window.window === view.Window.window
            if (own) { const p = n.mapFromItem(null, at.x, at.y); if (p.x >= 0 && p.y >= 0 && p.x <= n.width && p.y <= n.height) return }
            mascot.leftAlone()
        }
        property bool launcherOpen: false
        function toggleLauncher() { panel = ""; switcherOpen = false; overviewOpen = false; launcherOpen = !launcherOpen }

        // ── quick window switcher (Alt+Tab) ──
        property bool switcherOpen: false
        property bool switcherFromAlt: false
        property var switcherList: []
        property int switcherIndex: 0
        property int switcherAcross: 1          // how many windows the view has in a row: with rows, up and down go from one to the next
        function leapSwitcher(d) {
            const n = switcherList.length, a = switcherAcross
            if (a < 2 || n <= a) stepSwitcher(d); else switcherIndex = Math.max(0, Math.min(n - 1, switcherIndex + d * a))
        }
        function stepSwitcher(delta, fromAlt) {
            const d = delta < 0 ? -1 : 1
            if (!switcherOpen) {
                const m = windows.mru
                if (!m.length) return
                panel = ""; launcherOpen = false; overviewOpen = false
                switcherFromAlt = fromAlt === true
                switcherList = m
                switcherIndex = m.length > 1 ? (d > 0 ? 1 : m.length - 1) : 0
                switcherOpen = true
                windows.requestThumbs(m.map(w => w.uuid))
            } else {
                const n = switcherList.length
                if (!n) { switcherOpen = false; return }
                switcherIndex = (switcherIndex + d + n) % n
            }
        }
        function commitSwitcher() {
            const it = switcherList[switcherIndex]
            switcherOpen = false
            switcherFromAlt = false
            switcherList = []
            if (it) windows.activateUuid(it.uuid)
        }
        function cancelSwitcher() {
            switcherOpen = false
            switcherFromAlt = false
            switcherList = []
        }
        function closeSwitcherItem(uuid) {
            if (!uuid) return
            windows.closeUuid(uuid)
            const rest = switcherList.filter(w => w.uuid !== uuid)
            switcherList = rest
            if (!rest.length) switcherOpen = false
            else switcherIndex = Math.min(switcherIndex, rest.length - 1)
        }

        // ── overview with virtual desktops (Meta+Tab) and tiling suggestions ──
        property bool overviewOpen: false
        property string snapAssistSide: ""
        function toggleOverview() {
            panel = ""; launcherOpen = false; switcherOpen = false; snapAssistSide = ""
            overviewOpen = !overviewOpen
            if (overviewOpen) windows.requestThumbs(windows.list.map(w => w.uuid))
        }

        // captures: "zone", "window", "screen", "free" (drawn by hand), "text" (copies the text there is); and to record, "record" (an area), "record-window" or "record-screen".
        function capture(what, delaySec) { captureCtrl.start(what || "zone", delaySec) }
        function captureDirect(what) { captureCtrl.start(what || "screen", 0, true) }
        function paste(id) { system.clipboard.copy(id); panel = ""; Quickshell.execDetached([bin, "paste"]) }
        // Writes a character where the person was. The panel closes first; with `stay` it does not, and while `inserting` its window has to let go of the keyboard
        property bool inserting: false
        function insertText(ch, stay) {
            if (!ch || inserting) return
            const order = ["sh", "-c", '"$1" desktop emojis use "$2" --copy >/dev/null 2>&1 && "$1" paste', "sh", bin, ch] // untranslated
            if (stay !== true) { panel = ""; Quickshell.execDetached(order); return }
            inserting = true; typist.command = order; typist.running = true
        }
        // one of our apps, and where: launch("settings", "appearance")
        function launch(app, where) { launcherOpen = false; panel = ""; apps.opens("org.nakar." + app); Quickshell.execDetached([bin, "app", app].concat(where ? [where] : [])) }
        readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    }

    Process { id: typist; onExited: settled.restart() }
    Timer { id: settled; interval: 120; onTriggered: root.nakar.inserting = false }        // a moment for the app to take the keys
    Theme { id: theme }
    // Curve, border, shadow, and title bar of all windows
    // The light of the one in front rests when the computer saves or nobody is there, and when the person wants no motion
    readonly property bool lit: !!theme.windows.glow || !!theme.windows.current || !!theme.windows.corners || Array.isArray(theme.windows.border?.color)
    readonly property string frame: JSON.stringify(lit ? Object.assign({calm: device.quality !== "complete", still: effort.saving || effort.away || device.quality === "light" || !prefs.animations}, theme.windows) : theme.windows)
    onFrameChanged: reframe.restart()
    Timer { id: reframe; interval: 250; running: true; onTriggered: if (!theme.error) shape.running = true }
    Process { id: shape; command: [root.nakar.bin, "settings", "frame"]; stdinEnabled: true; onStarted: { write(root.frame + "\n"); stdinEnabled = false } onExited: stdinEnabled = true }
    // And the colours of the terminal
    readonly property string terminalLook: JSON.stringify(theme.terminal)
    onTerminalLookChanged: recolour.restart()
    Timer { id: recolour; interval: 250; running: true; onTriggered: if (!theme.error) painter.running = true }
    Process { id: painter; command: [root.nakar.bin, "desktop", "terminal-look"]; stdinEnabled: true; onStarted: { write(root.terminalLook + "\n"); stdinEnabled = false } onExited: stdinEnabled = true }
    // And the pointer
    readonly property string pointer: JSON.stringify({folder: theme.cursor})
    onPointerChanged: repoint.restart()
    Timer { id: repoint; interval: 250; running: true; onTriggered: if (!theme.error) hand.running = true }
    Process { id: hand; command: [root.nakar.bin, "settings", "theme-cursor"]; stdinEnabled: true; onStarted: { write(root.pointer + "\n"); stdinEnabled = false } onExited: stdinEnabled = true }
    ThemeSounds { id: themeSounds; theme: theme }
    Prefs { id: prefs }
    Widgets { id: widgets; theme: theme; bin: root.nakar.bin }
    Scenery { id: scenery; theme: theme; prefs: prefs }
    Windows {
        id: windows
        onOverviewRequested: root.nakar.toggleOverview()
        onSnapAssistRequested: side => root.nakar.snapAssistSide = side
    }
    Desktops { id: desktops; windows: windows }
    Closings { id: closings; windows: windows; desktops: desktops }
    Apps { id: apps; windows: windows; showRunning: !prefs.hasDesktopPrefs || !theme.supportsPref("dock.showRunning") || prefs.dock.showRunning }
    Finder { id: finder; nakar: root.nakar }
    Bin { id: trash; bin: root.nakar.bin }
    Service { id: service; warning: alerts.wanted }
    System { id: system; service: service }
    AppSound { id: appSound; sound: system.sound; apps: apps }
    Notices { id: notices; active: !theme.entry; prefs: prefs; clock: clock; windows: windows; desktops: desktops; apps: apps; quiets: alerts.wanted ? ["battery"] : [] }
    Alarms { id: alarms; notices: notices; clock: clock; bin: root.nakar.bin }
    Alerts { id: alerts; system: system; clock: clock; bin: root.nakar.bin; wanted: theme.draws.includes("alerts") }
    Agenda { id: agenda; notices: notices; clock: clock; onOpenRequested: if (root.nakar.panel !== "today") root.nakar.show("today", "calendar") }
    Mode { id: mode; clock: clock }
    Projection { id: projection; nakar: root.nakar }
    Terminal { id: terminal; nakar: root.nakar }
    Effort { id: effort; system: system; windows: windows; desktops: desktops }
    Sky { id: sky; bin: root.nakar.bin; online: system.network.connected }
    Orders { id: orders; nakar: root.nakar }
    Mascot { id: mascot; nakar: root.nakar }
    Moments { id: moments; nakar: root.nakar }
    Saver { id: saver; nakar: root.nakar }
    Variants { model: saver.showing ? Quickshell.screens : []; SaverSlot { required property var modelData; screen: modelData; nakar: root.nakar } }
    Tour { id: tour; nakar: root.nakar }
    Variants { model: moments.now ? Quickshell.screens : []; MomentSlot { required property var modelData; screen: modelData; nakar: root.nakar } }
    LazyLoader { active: tour.active; TourSlot { nakar: root.nakar; screen: Quickshell.screens[0] } }
    LazyLoader { active: mascot.out && !mascot.hosted; MascotSlot { nakar: root.nakar; screen: Quickshell.screens[0] } }
    LazyLoader { active: mascot.seaway !== 0; SeaSlot { nakar: root.nakar; screen: Quickshell.screens[0] } }
    Device { id: device; prefs: prefs }
    Capture { id: captureCtrl; nakar: root.nakar }
    SystemClock { id: clock; precision: SystemClock.Minutes }

    // Syncs the active look (theme, mode, and wallpaper) for the lock screen (`kscreenlocker`) via Rust with no shell or polling
    LockStyle { id: lockStyle; theme: theme }
    readonly property var lockCfg: ({
        dark: theme.night ? "true" : "false",
        font: theme.font,
        radius: String(theme.radius),
        surface: String(theme.colors.surface),
        raised: String(theme.colors.raised),
        text: String(theme.colors.text),
        muted: String(theme.colors.muted),
        accent: String(theme.colors.accent),
        onAccent: String(theme.colors.onAccent),
        danger: theme.night ? "#ff7a75" : "#c02a2a",
        wallpaper: lockStyle.photo(theme.night) || scenery.still || scenery.file || "",
        clockFormat: Parts.LocalTime.format, clockPlace: lockStyle.place, clockSize: String(lockStyle.size), clockStack: lockStyle.stack ? "true" : "false", clockAccent: lockStyle.accent ? "true" : "false",
        veil: String(lockStyle.veil), bare: lockStyle.bare ? "true" : "false",
        view: lockStyle.view, choice: lockStyle.choice, words: lockStyle.words, host: system.about.host,
        quality: device.quality, animated: prefs.animations ? "true" : "false",
        showNotices: prefs.notifications.showOnLock !== "off" ? "true" : "false"
    })
    property string lastLockJson: ""
    property string pendingLockJson: ""
    function syncLockConfig() {
        const payload = JSON.stringify(lockCfg)
        if (payload === lastLockJson && !lockSyncProc.running) return
        pendingLockJson = payload
        if (lockSyncProc.running) return
        flushLockConfig()
    }
    function flushLockConfig() {
        if (!pendingLockJson || pendingLockJson === lastLockJson) {
            pendingLockJson = ""
            return
        }
        const payload = pendingLockJson
        pendingLockJson = ""
        lockSyncProc.inFlight = payload
        lockSyncProc.command = [root.nakar.bin, "desktop", "lock-look"]
        lockSyncProc.running = true
    }
    Process {
        id: lockSyncProc
        property string inFlight: ""
        stdinEnabled: true
        onStarted: { write(inFlight); stdinEnabled = false }
        onExited: code => {
            stdinEnabled = true
            if (code === 0) root.lastLockJson = inFlight
            inFlight = ""
            if (root.pendingLockJson && root.pendingLockJson !== root.lastLockJson) {
                Qt.callLater(root.flushLockConfig)
            }
        }
    }
    onLockCfgChanged: syncLockConfig()
    Component.onCompleted: syncLockConfig()

    Variants {
        model: Quickshell.screens
        Scope {
            id: display
            required property var modelData
            Wallpaper { nakar: root.nakar; screen: display.modelData; onMenu: (x, y) => desktopMenu.openAt(x, y) }
            DesktopMenu { id: desktopMenu; nakar: root.nakar; screen: display.modelData }
            // space left free for widgets
            function taken(edge) { return [bar, dock].reduce((n, s) => n + (s.visible && s.effectiveEdge === edge ? s.room : 0), 0) }
            readonly property rect free: Qt.rect(taken("left"), taken("top"), modelData.width - taken("left") - taken("right"), modelData.height - taken("top") - taken("bottom"))
            Blend { nakar: root.nakar; screen: display.modelData; onFillingChanged: root.nakar.fillings = Object.assign({}, root.nakar.fillings, {[display.modelData.name]: filling}) }
            WidgetEditor { nakar: root.nakar; screen: display.modelData; free: display.free }
            Outside { nakar: root.nakar; screen: display.modelData; bar: bar; dock: dock }
            Slot { id: bar; name: "bar"; nakar: root.nakar; screen: display.modelData; onCarriesChanged: windows.carry(display.modelData.name, carries); Component.onDestruction: windows.carry(display.modelData.name, false) }
            Slot { id: dock; name: "dock"; nakar: root.nakar; screen: display.modelData }
            Variants {
                model: widgets.uses
                WidgetSlot {
                    required property string modelData
                    use: modelData; nakar: root.nakar; screen: display.modelData; free: display.free
                    onMenu: (use, x, y) => { const k = theme.scaling(display.modelData), p = widgets.spot(place, free.width / k, free.height / k); desktopMenu.openWidget(use, p.x * k + x + free.x, p.y * k + y + free.y) }
                }
            }
        }
    }
    // A theme with "entry" draws everything in its own process. If it crashes, the neutral look returns.
    Process {
        running: theme.entry !== ""
        command: ["quickshell", "-p", theme.source + "/" + theme.entry]
        onExited: code => { if (theme.entry) { console.warn("Theme: theme desktop exited with code", code); theme.viewFailed("entry") } }
    }
    // Brightness, night light, clipboard, and session. With a theme that draws the whole desktop it also receives notifications.
    Process {
        id: helper
        running: true
        command: [root.nakar.bin, "service"].concat(theme.entry ? [] : ["--no-notices"])
        onCommandChanged: if (running) running = false; else helperRetry.restart()
        onExited: helperRetry.start()
    }
    Timer { id: helperRetry; interval: 2000; onTriggered: helper.running = true }
    PanelsSlot { nakar: root.nakar }
    View { slot: "panels"; nakar: root.nakar; active: theme.draws.length > 0 }        // the windows of a theme that draws some panels itself
    LauncherSlot { id: launcher; nakar: root.nakar }
    SwitcherSlot { id: switcher; nakar: root.nakar }
    OverviewSlot { id: overviewSlot; nakar: root.nakar }
    SnapAssistSlot { id: snapAssistSlot; nakar: root.nakar }
    CaptureSlot { id: captureSlot; nakar: root.nakar }
    PasswordSlot { nakar: root.nakar }

    IpcHandler {
        target: "prefs"
        function status(): string {
            return JSON.stringify(Object.assign({}, prefs.snapshot(), {
                quality: device.quality,
                effort: effort.snapshot(),
                supports: theme.supports,
                activeWidgets: widgets.uses,
                quiet: notices.quiet,
                noticePosition: notices.position,
                noticeTimeoutMs: notices.timeoutMs
            }))
        }
        function rotateNext(): void { scenery.nextWallpaper() }
    }
    IpcHandler {
        target: "theme"
        function set(path: string): void { theme.select(path) }
        function reset(): void { theme.select("") }
        function status(): string {
            return JSON.stringify({name: theme.name, error: theme.error, fallen: Object.keys(theme.fallen), panels: theme.ownPanels ? "theme" : "base", accent: theme.colors.accent, revision: theme.revision})
        }
    }
    IpcHandler {
        target: "saver"
        function status(): string { return JSON.stringify(saver.snapshot()) }
        function start(): void { saver.start(true) }
        function stop(): void { saver.stop() }
        function set(change: string): void { saver.set(JSON.parse(change)) }
        function choose(id: string): string { return String(saver.choose(id)) }
    }
    IpcHandler {
        target: "sounds"
        function play(name: string): void { themeSounds.play(name) }
        function own(name: string): void { Sound.play(name) }
        function turn(on: bool): void { themeSounds.setOn(on) }
        function volume(v: real): void { themeSounds.setVolume(v) }
        function status(): string { return JSON.stringify({names: Object.keys(theme.sounds), on: themeSounds.on, volume: themeSounds.volume, recent: themeSounds.recent, file: Sound.last}) }
    }
    IpcHandler {
        target: "alerts"
        function status(): string { return JSON.stringify(alerts.status()) }
        function drive(event: string): void { alerts.drive(JSON.parse(event)) }
        function act(): void { alerts.act() }
        function dismiss(): void { alerts.dismiss() }
    }
    IpcHandler {
        target: "agenda"
        function status(): string { return JSON.stringify({events: agenda.events, country: agenda.country, place: agenda.place, later: agenda.later.length}) }
        function save(event: string): string { return agenda.save(JSON.parse(event)) }
        function remove(id: string): void { agenda.remove(id) }
        function choose(country: string): void { agenda.choose(country) }
        function on(date: string): string { const d = agenda.day(date); return JSON.stringify({holiday: agenda.holiday(d), events: agenda.on(d).map(e => e.title)}) }
        function check(): void { agenda.check() }
    }
    IpcHandler {
        target: "alarms"
        function status(): string { return JSON.stringify({sound: String(alarms.playing).split("/").pop(), ringing: alarms.ringing.map(r => r.id), later: alarms.later.length, next: alarms.upcoming ? alarms.upcoming.at : 0}) }
    }
    IpcHandler {
        target: "sky"
        function refresh(): void { sky.reload() }
        function status(): string { return JSON.stringify(sky.now) }
    }
    IpcHandler {
        target: "wallpaper"
        function set(what: string): void { scenery.set(what) }
        function status(): string { return JSON.stringify({chosen: scenery.chosen, file: scenery.file, still: scenery.still, list: scenery.list.map(w => w.id)}) }
    }
    IpcHandler {
        target: "windows"
        function list(): string { return JSON.stringify(windows.snapshot()) }
        function toggle(row: int): void { windows.toggle(row) }
        function close(row: int): void { windows.close(row) }
        function arrange(how: string): void { windows.arrange(how) }
        function pip(): void { windows.togglePip(-1) }
        function minimizeOthers(): void { windows.minimizeOthers(-1) }
        // the ones that fill a screen, as the bar sees them
        function filled(): string { return JSON.stringify(Object.keys(root.nakar.fillings).map(s => { const f = root.nakar.fillings[s], w = f && windows.list.find(w => w.uuid === f.uuid); return f ? {screen: s, title: f.title, titled: f.titled, color: String(f.color), ink: String(f.ink), line: f.line !== "", top: w?.geometry?.y, height: w?.geometry?.height} : null }).filter(f => f)) }
        function snapStatus(): string { return JSON.stringify({ side: root.nakar.snapAssistSide }) }
        function thumbs(): string { return JSON.stringify(windows.thumbs) }
    }
    IpcHandler {
        target: "desktops"
        function list(): string { return JSON.stringify(desktops.snapshot()) }
        function switchTo(id: string): void { desktops.switchTo(id) }
        function create(name: string): void { desktops.create(name) }
        function remove(id: string): void { desktops.remove(id) }
        function rename(id: string, name: string): void { desktops.rename(id, name) }
        function moveWindow(row: int, id: string): void { desktops.moveWindow(row, id) }
    }
    IpcHandler {
        target: "switcher"
        function next(): void { root.nakar.stepSwitcher(1, false) }
        function prev(): void { root.nakar.stepSwitcher(-1, false) }
        function nextAlt(): void { root.nakar.stepSwitcher(1, true) }
        function prevAlt(): void { root.nakar.stepSwitcher(-1, true) }
        function commit(): void { root.nakar.commitSwitcher() }
        function cancel(): void { root.nakar.cancelSwitcher() }
        function status(): string {
            return JSON.stringify({
                open: root.nakar.switcherOpen,
                index: root.nakar.switcherIndex,
                count: root.nakar.switcherList.length,
                titles: root.nakar.switcherList.map(w => w.title)
            })
        }
    }
    IpcHandler {
        target: "overview"
        function toggle(): void { root.nakar.toggleOverview() }
        function open(): void { if (!root.nakar.overviewOpen) root.nakar.toggleOverview() }
        function close(): void { root.nakar.overviewOpen = false }
        function status(): string { return JSON.stringify({open: root.nakar.overviewOpen, desktops: desktops.snapshot(), windows: windows.list.length}) }
    }
    IpcHandler {
        target: "apps"
        function pin(id: string): void { apps.pin(id) }
        function unpin(id: string): void { apps.unpin(id) }
        function move(id: string, to: int): void { apps.movePin(id, to) }
        function dock(): string { return JSON.stringify(apps.dock.map(id => { const i = apps.info(id); return {id: id, name: i.name, pinned: i.pinned, windows: i.windows.length, active: i.active, opening: i.opening} })) }
    }
    IpcHandler {
        target: "widgets"
        function status(): string { return JSON.stringify(widgets.snapshot()) }
        function edit(use: string): void { widgets.edit(use) }
        function done(): void { widgets.editing = false }
    }
    IpcHandler {
        target: "panel"
        function toggle(): void { root.nakar.show("control") }
        function open(name: string): void { root.nakar.show(name) }
        function page(name: string, page: string): void { if (root.nakar.panel === name) root.nakar.panelPage = page; else root.nakar.show(name, page) }
        function project(): void { if (projection.shown) projection.step(1); else root.nakar.show("project") }       // again, the next way
        function projected(): string { return JSON.stringify({mode: projection.mode, index: projection.index, others: projection.others.length, busy: projection.busy, error: projection.error}) }
        function terminal(): void { if (theme.draws.includes("terminal") && !theme.fallen.panels) root.nakar.show("terminal"); else terminal.open("") }       // a theme that does not draw it: the real one
        function type(line: string): void { terminal.run(line) }
        function typed(): string { return JSON.stringify({busy: terminal.busy, folder: terminal.place, lines: terminal.lines.map(l => l.kind + " " + l.text)}) }
        function status(): string { return JSON.stringify({open: root.nakar.panelOpen, panel: root.nakar.panel || root.nakar.aside, page: root.nakar.panelPage, quality: device.quality, system: system.snapshot()}) }
    }
    IpcHandler {
        target: "notices"
        function status(): string { return JSON.stringify({count: notices.count, fresh: notices.fresh.length, unseen: notices.unseen, quiet: notices.quiet, until: notices.until, silent: notices.silent, sound: notices.lastSound, titles: notices.list.map(n => n.title), ids: notices.list.map(n => String(n.id))}) }
        function quiet(on: bool): void { notices.setQuiet(on) }
        function quietFor(minutes: int): void { notices.quietFor(minutes) }
        function silence(app: string, on: bool): void { notices.silence(app, on) }
        function clear(): void { notices.clear() }
        function press(id: string, key: string): void { notices.act(id, key) }
        function open(id: string): void { notices.open(notices.list.find(n => String(n.id) === id)?.id) }
    }
    IpcHandler {
        target: "capture"
        function start(what: string): void { captureCtrl.start(what || "zone") }
        function direct(what: string): void { captureCtrl.start(what || "screen", 0, true) }
        function delay(sec: int): void { captureCtrl.delay = Math.max(0, Math.min(10, sec)) }
        function repeat(): void { captureCtrl.repeatLastZone() }
        function cancel(): void { captureCtrl.cancel() }
        function save(): void { captureCtrl.saveToast() }
        function copy(): void { captureCtrl.copyToast() }
        function read(): void { captureCtrl.readToast() }
        function throwAway(): void { captureCtrl.deleteToast() }
        function prefer(json: string): void { captureCtrl.prefer(JSON.parse(json)) }
        function annotate(): void { captureCtrl.annotateToast() }
        function dismiss(): void { captureCtrl.dismissToast() }
        function stopRecording(): void { captureCtrl.stopRecording() }
        function pauseRecording(): void { captureCtrl.pauseRecording() }
        function status(): string { return JSON.stringify(captureCtrl.status()) }
    }
    Connections {
        target: service
        property real last: 0
        // Held down it goes steadily, about ten steps a second, whatever the keyboard's own speed
        function onHeld(action, again) {
            const now = Date.now()
            if (again && now - last < 90) return
            last = now
            const name = {VolumeUp: "volumeUp", VolumeDown: "volumeDown", BrightnessUp: "brighter", BrightnessDown: "dimmer"}[action]
            if (name) keyOrders.run(name)
        }
    }
    IpcHandler {
        id: keyOrders
        target: "orders"        // what hardware keys and shortcuts request
        function run(name: string): void {
            const s = system, n = root.nakar
            const all = {
                volumeUp: () => s.sound.setVolume(s.sound.volume + .05), volumeDown: () => s.sound.setVolume(s.sound.volume - .05), mute: () => s.sound.toggleMute(), mic: () => s.sound.toggleMic(),
                brighter: () => s.brightness.set(s.brightness.level + .05), dimmer: () => s.brightness.set(s.brightness.level - .05),
                play: () => s.media.toggle(), next: () => s.media.next(), previous: () => s.media.previous(),
                shotArea: () => n.capture("zone"), shotScreen: () => n.captureDirect("screen"), shotWindow: () => n.captureDirect("window"),
                shotText: () => n.capture("text"), recordArea: () => n.capture("record"),
                pip: () => windows.togglePip(-1),
                minimizeOthers: () => windows.minimizeOthers(-1),
                lock: () => s.session.go("lock"), overview: () => n.toggleOverview(), mode: () => mode.toggle(), quiet: () => notices.setQuiet(!notices.quiet)
            }
            if (all[name]) all[name](); else console.warn("Orden desconocida:", name)
        }
        function ask(text: string): void { orders.ask(text, r => orders.last = r) }      // in plain words: "open the gallery"
        function answer(): string { return JSON.stringify(orders.last) }
    }
    IpcHandler {
        target: "mascot"
        function call(): void { mascot.summon() }
        function hear(): void { mascot.listen() }
        function refresh(): void { mascot.voice.look() }      // a voice was downloaded or removed
        function ask(text: string): void { mascot.summon(text) }
        function home(): void { mascot.home() }
        function quiet(): void { mascot.quietDown() }
        function press(id: string): void { mascot.press(id) }
        function say(text: string): void { if (mascot.come("umbrella")) mascot.after(1500, () => mascot.say(text)) }
        function moment(kind: string, what: string): string { return String(mascot.moment(kind, [what], {come: true, need: 0, every: 0})) }
        function news(): void { mascot.agent.look() }                    // check PRs now
        function drop(paths: string): void { mascot.errands.take(paths.split("\n")) }      // as if dropped onto it
        function found(id: string): string { return mascot.treasures.found(id) }
        function returned(ms: int): void { mascot.awaySince = Date.now() - ms; mascot.goneFor = ms; mascot.welcome() }      // as if returning now
        function hurry(): void { const f = mascot.focus; f.keep(f.on ? {until: Date.now()} : {rest: Date.now()}); f.over() }       // the session ends now
        function letter(path: string): void { mascot.bottles.openFile(path) }      // a .bottle file
        function send(json: string): void { mascot.bottles.send(JSON.parse(json), () => {}) }
        function prank(name: string): void { mascot.prank(name) }
        function friend(said: string): string { return String(mascot.friend(said)) }      // a gesture that arrived through Social
        function figure(id: string): string { return String(mascot.setFigure(id)) }       // which of the figures of the theme
        function status(): string { return JSON.stringify(mascot.snapshot()) }
    }
    IpcHandler {
        target: "tour"
        function start(): string { return tour.start() ? "ok" : "no" }      // "no": the theme brings its own entry
        function next(): void { tour.next() }
        function back(): void { tour.back() }
        function stop(): void { tour.stop() }
        function status(): string { return JSON.stringify(tour.snapshot()) }
    }
    IpcHandler {
        target: "moments"
        function play(kind: string, how: string): string { return moments.play(kind, how) ? "ok" : "no" }
        function preview(kind: string): string { return moments.play(kind, "", true) ? "ok" : "no" }      // only to see it: nothing is turned off
        function status(): string { return JSON.stringify(moments.snapshot()) }
    }
    IpcHandler {
        target: "mode"
        function set(what: string): void { mode.set(what) }
        function toggle(): void { mode.toggle() }
        function status(): string { return JSON.stringify({chosen: mode.chosen, dark: mode.dark, from: mode.from, to: mode.to}) }
    }
    IpcHandler {
        target: "launcher"
        function toggle(): void { root.nakar.toggleLauncher() }
        function search(text: string): string { return JSON.stringify(apps.search(text).map(a => a.name)) }
        function type(text: string): void { finder.text = text }
        function results(): string { return JSON.stringify(finder.results.map(r => [r.kind, r.title])) }
        function status(): string { return root.nakar.launcherOpen ? "open" : "closed" }
    }
}
