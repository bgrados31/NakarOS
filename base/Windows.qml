// Open windows. Only file that knows about the window manager (KWin, via TasksModel).
import QtQuick
import Quickshell
import Quickshell.Io
import org.kde.taskmanager as TM

Scope {
    id: root
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    readonly property int count: tasks.count
    signal overviewRequested()
    signal snapAssistRequested(string side)
    property var minimizedByShake: []

    // Roles for views: display, decoration (icon), IsActive, IsMinimized, AppId.
    readonly property TM.TasksModel model: TM.TasksModel {
        id: tasks
        groupMode: TM.TasksModel.GroupDisabled
        sortMode: TM.TasksModel.SortDisabled
    }

    // Active window and open apps, for views that do not iterate the list.
    property string activeTitle: ""
    property var activeIcon: null
    property string activeUuid: ""
    property var openIds: []
    property var list: []       // all: {row, app, title, icon, active, minimized, waiting, uuid, pid, desktops, allDesktops, keepAbove, maximized, fullscreen, geometry, screenGeometry}
    property var mruOrder: []   // most recently used order (UUIDs)
    readonly property var mru: {
        const byId = {}
        for (const w of list) if (w.uuid) byId[w.uuid] = w
        const out = []
        for (const id of mruOrder) if (byId[id]) { out.push(byId[id]); delete byId[id] }
        for (const w of list) if (!w.uuid || byId[w.uuid]) out.push(w)
        return out
    }

    // Thumbnail fallback via ScreenShot2 when PipeWire is unavailable or the window is minimized.
    property bool pipewireOk: !(Quickshell.env("PIPEWIRE_REMOTE") ?? "").includes("nonexistent")
    property var thumbs: ({})
    property var thumbAt: ({})
    property int thumbRev: 0
    property var thumbQueue: []

    function requestThumb(uuid, force) {
        if (!uuid) return
        if (!force && thumbs[uuid] && (Date.now() - (thumbAt[uuid] ?? 0)) < 1500) return
        if (!thumbQueue.includes(uuid)) thumbQueue = thumbQueue.concat([uuid])
        thumbBatch.restart()
    }
    function requestThumbs(uuids) {
        let added = false
        const q = thumbQueue.slice()
        for (const u of uuids ?? []) {
            if (u && !q.includes(u)) { q.push(u); added = true }
        }
        if (added) { thumbQueue = q; thumbBatch.restart() }
    }
    function flushThumbs() {
        if (!thumbQueue.length) return
        if (thumbProc.running) { thumbRetry.restart(); return }
        const batch = thumbQueue.slice()
        thumbQueue = []
        const living = list.map(w => w.uuid).filter(u => u).join(",")
        thumbProc.command = [root.bin, "desktop", "thumbnails", "--max", "480", "--alive", living].concat(batch)
        thumbProc.running = true
    }
    Timer { id: thumbBatch; interval: 25; onTriggered: root.flushThumbs() }
    Timer { id: thumbRetry; interval: 120; onTriggered: root.flushThumbs() }
    Process {
        id: thumbProc
        stdout: SplitParser {
            onRead: line => {
                let r
                try { r = JSON.parse(line) } catch (e) { return }
                if (!r.ok || !r.uuid || !r.path) return
                const next = Object.assign({}, root.thumbs)
                root.thumbRev++
                next[r.uuid] = "file://" + r.path + "?r=" + root.thumbRev
                root.thumbs = next
                root.thumbAt[r.uuid] = Date.now()
            }
        }
        onExited: if (root.thumbQueue.length) thumbBatch.restart()
    }

    // How much memory each window's program takes, with what it started: {pid: bytes}. Asked for with weigh(), when it is going to be shown
    property var memory: ({})
    function weigh() {
        const pids = list.map(w => w.pid).filter((p, i, l) => p > 1 && l.indexOf(p) === i)
        if (!pids.length || scales.running) return
        scales.command = [bin, "activity", "memory"].concat(pids); scales.running = true
    }
    Process {
        id: scales
        stdout: StdioCollector { onStreamFinished: { try { root.memory = JSON.parse(text) } catch (e) {} } }
    }

    function toStrings(val) {
        if (!val) return []
        if (Array.isArray(val)) return val.map(x => String(x))
        if (typeof val === "object" && typeof val.length === "number") {
            const out = []
            for (let k = 0; k < val.length; k++) out.push(String(val[k]))
            return out
        }
        return typeof val === "string" && val ? [val] : []
    }

    function touchMru(uuid) {
        if (!uuid) return
        if (mruOrder[0] === uuid) return
        mruOrder = [uuid].concat(mruOrder.filter(u => u !== uuid))
    }

    function refresh() {
        const has = (i, r) => tasks.data(i, r) === true
        const T = TM.AbstractTasksModel
        list = Array.from({length: tasks.count}, (_, row) => {
            const i = tasks.makeModelIndex(row)
            const desktops = toStrings(tasks.data(i, T.VirtualDesktops))
            return {
                row: row,
                app: String(tasks.data(i, T.AppId) ?? "").replace(/\.desktop$/, ""),
                title: tasks.data(i, Qt.DisplayRole) ?? "",
                icon: tasks.data(i, Qt.DecorationRole),
                active: has(i, T.IsActive),
                minimized: has(i, T.IsMinimized),
                waiting: has(i, T.IsDemandingAttention),
                uuid: String(tasks.data(i, T.WinIdList)?.[0] ?? ""),
                pid: Number(tasks.data(i, T.AppPid) ?? 0),
                desktops: desktops,
                allDesktops: has(i, T.IsOnAllVirtualDesktops),
                keepAbove: has(i, T.IsKeepAbove),
                maximized: has(i, T.IsMaximized),
                fullscreen: has(i, T.IsFullScreen),
                geometry: tasks.data(i, T.Geometry),
                screenGeometry: tasks.data(i, T.ScreenGeometry)
            }
        })
        const at = tasks.activeTask, on = at.valid && tasks.data(at, T.IsActive)
        activeTitle = on ? tasks.data(at, Qt.DisplayRole) ?? "" : ""
        activeIcon = on ? tasks.data(at, Qt.DecorationRole) : null
        activeUuid = on ? String(tasks.data(at, T.WinIdList)?.[0] ?? "") : ""
        openIds = list.map(w => w.app)
        const alive = new Set(list.map(w => w.uuid).filter(u => u))
        const thumbKeys = Object.keys(thumbs)
        if (thumbKeys.some(u => !alive.has(u))) {
            const clean = {}
            for (const u of thumbKeys) if (alive.has(u)) clean[u] = thumbs[u]
            thumbs = clean
            Quickshell.execDetached([root.bin, "desktop", "thumbnails", "--clean"].concat(Array.from(alive)))
        }
        const pruned = mruOrder.filter(u => alive.has(u))
        for (const w of list) if (w.uuid && !pruned.includes(w.uuid)) pruned.push(w.uuid)
        if (activeUuid) {
            const idx = pruned.indexOf(activeUuid)
            if (idx > 0) { pruned.splice(idx, 1); pruned.unshift(activeUuid) }
            else if (idx < 0) pruned.unshift(activeUuid)
        }
        mruOrder = pruned
    }

    Connections {
        target: tasks
        function onActiveTaskChanged() { Qt.callLater(root.refresh) }
        function onCountChanged() { Qt.callLater(root.refresh) }
        function onDataChanged() { Qt.callLater(root.refresh) }
        function onRowsMoved() { Qt.callLater(root.refresh) }
    }

    // Small preview of a window (receives `uuid` and optionally `nakar`)
    readonly property url thumb: Qt.resolvedUrl("Thumb.qml")

    function valid(row) { return row >= 0 && row < tasks.count }
    function rowByUuid(uuid) { return list.find(w => w.uuid === uuid)?.row ?? -1 }
    // Like Windows: the active window minimizes, any other comes to the front.
    function toggle(row) {
        if (!valid(row)) return
        const index = tasks.makeModelIndex(row)
        if (tasks.data(index, TM.AbstractTasksModel.IsActive)) tasks.requestToggleMinimized(index)
        else tasks.requestActivate(index)
    }
    function activate(row) { if (valid(row)) tasks.requestActivate(tasks.makeModelIndex(row)) }
    function minimize(row) { if (valid(row) && !tasks.data(tasks.makeModelIndex(row), TM.AbstractTasksModel.IsMinimized)) tasks.requestToggleMinimized(tasks.makeModelIndex(row)) }
    function activateUuid(uuid) { const r = rowByUuid(uuid); if (r >= 0) activate(r) }
    function moveToDesktop(row, desktopId) {
        if (!valid(row) || !desktopId) return
        tasks.requestVirtualDesktops(tasks.makeModelIndex(row), [String(desktopId)])
    }
    function moveUuidToDesktop(uuid, desktopId) { const r = rowByUuid(uuid); if (r >= 0) moveToDesktop(r, desktopId) }
    function toggleAllDesktops(row) {
        if (!valid(row)) return
        tasks.requestVirtualDesktops(tasks.makeModelIndex(row), [])
    }
    function toggleKeepAbove(row) { if (valid(row)) tasks.requestToggleKeepAbove(tasks.makeModelIndex(row)) }
    function togglePip(row) {
        const r = row !== undefined && row >= 0 ? row : rowByUuid(activeUuid)
        if (!valid(r)) return
        const idx = tasks.makeModelIndex(r)
        tasks.requestToggleKeepAbove(idx)
        const w = list.find(x => x.row === r)
        if (w && !w.allDesktops) tasks.requestVirtualDesktops(idx, [])
    }
    function minimizeOthers(keepRow) {
        const r = keepRow !== undefined && keepRow >= 0 ? keepRow : rowByUuid(activeUuid)
        const keep = list.find(x => x.row === r)
        if (!keep) return
        if (minimizedByShake.length > 0) {
            for (const u of minimizedByShake) {
                const rr = rowByUuid(u)
                if (rr >= 0) tasks.requestActivate(tasks.makeModelIndex(rr))
            }
            minimizedByShake = []
            tasks.requestActivate(tasks.makeModelIndex(r))
            return
        }
        const hidden = []
        for (const w of list) {
            if (w.uuid && w.uuid !== keep.uuid && !w.minimized) {
                tasks.requestToggleMinimized(tasks.makeModelIndex(w.row))
                hidden.push(w.uuid)
            }
        }
        minimizedByShake = hidden
    }
    // Arrange the active window: KWin does it with its own commands, including keyboard shortcuts.
    // untranslated: from here
    readonly property var orders: ({left: "Quick Tile Left", right: "Quick Tile Right", topLeft: "Quick Tile Top Left", topRight: "Quick Tile Top Right", bottomLeft: "Quick Tile Bottom Left", bottomRight: "Quick Tile Bottom Right",
        top: "Quick Tile Top", bottom: "Quick Tile Bottom", max: "Maximize", center: "Move Center", full: "Fullscreen", above: "Above Other Windows", minimize: "Minimize", close: "Close", nextScreen: "to Next Screen"})
    function order(name) { Quickshell.execDetached(["busctl", "--user", "call", "org.kde.kglobalaccel", "/component/kwin", "org.kde.kglobalaccel.Component", "invokeShortcut", "s", name]) }
    function arrange(how, skipAssist) {
        if (!orders[how]) return
        order("Window " + orders[how])
        if (!skipAssist && (how === "left" || how === "right")) {
            const others = list.filter(w => w.uuid !== activeUuid && !w.minimized)
            if (others.length > 0) snapAssistRequested(how === "left" ? "right" : "left")
        }
    }
    function overview() { overviewRequested() }
    function kwinOverview() { order("Overview") }
    function showDesktop() { order("Show Desktop") }
    // untranslated: to here
    function toggleMaximized(row) { if (valid(row)) tasks.requestToggleMaximized(tasks.makeModelIndex(row)) }
    function settle() { settles.restart() }                    // the bar grew: what is under it moves away
    Timer { id: settles; interval: 250; onTriggered: root.tell(["settle"]) }
    function menu(uuid) { tell(["menu", "s", uuid]) }        // the one of the window, where the pointer is
    // The screens whose bar carries the title of the window that fills them. KWin forgets it if this process ends (windows/order.cpp)
    property var carrying: []
    function carry(screen, on) { const l = carrying.filter(s => s !== screen).concat(on ? [screen] : []); if (String(l) !== String(carrying)) { carrying = l; carries.restart() } }
    FileView { id: slate; path: (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/nakar-bar.json"; preload: false; printErrors: false; atomicWrites: true }      // and for our apps, that draw their own
    Timer { id: carries; interval: 30; onTriggered: { slate.setText(JSON.stringify(root.carrying)); root.tell(["fold", "as", String(root.carrying.length)].concat(root.carrying)) } }
    Component.onCompleted: carries.start()
    function tell(what) { Quickshell.execDetached(["busctl", "--user", "call", "org.kde.KWin", "/org/nakar/Windows", "org.nakar.Windows"].concat(what)) } // untranslated
    function close(row) { if (valid(row)) tasks.requestClose(tasks.makeModelIndex(row)) }
    function closeUuid(uuid) { const r = rowByUuid(uuid); if (r >= 0) close(r) }
    function snapshot() {
        return Array.from({length: tasks.count}, (_, row) => {
            const index = tasks.makeModelIndex(row)
            const T = TM.AbstractTasksModel
            const d = toStrings(tasks.data(index, T.VirtualDesktops))
            return {app: tasks.data(index, T.AppId),
                    title: tasks.data(index, Qt.DisplayRole) ?? "",
                    uuid: String(tasks.data(index, T.WinIdList)?.[0] ?? ""),
                    desktops: d,
                    active: tasks.data(index, T.IsActive),
                    minimized: tasks.data(index, T.IsMinimized)}
        })
    }
}
