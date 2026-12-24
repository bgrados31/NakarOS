pragma Singleton
// KWin windows in the shape Quickshell gives to Hyprland's.
// Only for themes written before NakarOS. New themes use nakar.windows.
import QtQuick
import Quickshell
import org.kde.taskmanager as TM

Singleton {
    id: root
    readonly property QtObject toplevels: QtObject { property var values: [] }
    property var activeToplevel: null
    signal opened(var window)
    signal closed(var window)
    signal renamed(var window)
    signal moved(var window)        // to another desktop, minimized, or restored
    signal screenMoved(var window)
    property var recent: []         // addresses, most recently used first

    function rebuild() {
        const list = []
        for (let i = 0; i < windows.count; i++) if (windows.objectAt(i)?.real) list.push(windows.objectAt(i))
        toplevels.values = list
        refocus()
    }
    function refocus() {
        const now = toplevels.values.find(w => w.activated) ?? null
        const known = toplevels.values.map(w => w.address)
        const list = (now ? [now.address] : []).concat(recent.concat(known).filter(a => a !== now?.address && known.includes(a)))
        recent = [...new Set(list)]
        activeToplevel = now
    }
    function byAddress(address) {
        const id = String(address).replace(/^(address:)?(0x)?/, "")
        return toplevels.values.find(w => w.address === id) ?? null
    }

    TM.VirtualDesktopInfo { id: desktops }
    readonly property alias desktopIds: desktops.desktopIds
    readonly property int desktop: Math.max(1, desktops.desktopIds.indexOf(desktops.currentDesktop) + 1)
    function goTo(number) { if (desktops.desktopIds[number - 1] !== undefined) desktops.requestActivate(desktops.desktopIds[number - 1]) }

    TM.TasksModel { id: tasks; groupMode: TM.TasksModel.GroupDisabled; sortMode: TM.TasksModel.SortDisabled }
    Instantiator {
        id: windows
        model: tasks
        onObjectAdded: (i, w) => { if (w.real) { root.rebuild(); root.opened(w) } }
        onObjectRemoved: (i, w) => { if (w.real) { root.rebuild(); root.closed(w) } }
        delegate: QtObject {
            id: win
            required property var model
            required property int index
            // KDE also lists applications that are starting and have no window yet.
            readonly property bool real: model.IsWindow === true
            readonly property string appId: String(model.AppId ?? "").replace(/\.desktop$/, "")
            readonly property string title: model.display ?? ""
            readonly property bool activated: model.IsActive === true
            readonly property bool minimized: model.IsMinimized === true
            readonly property bool maximized: model.IsMaximized === true
            readonly property bool fullscreen: model.IsFullScreen === true
            // A stable number from KWin's identifier: Hyprland code expects hexadecimal.
            readonly property string address: String(model.WinIdList ? model.WinIdList[0] : "").replace(/[^0-9a-f]/gi, "").slice(0, 12)
            readonly property var wayland: win
            readonly property var handle: win
            readonly property var screens: Quickshell.screens.filter(s => s.x === model.ScreenGeometry?.x && s.y === model.ScreenGeometry?.y)
            readonly property string screenName: screens[0]?.name ?? ""
            readonly property int desktop: model.IsOnAllVirtualDesktops || !model.VirtualDesktops?.length ? root.desktop
                : root.desktopIds.indexOf(model.VirtualDesktops[0]) + 1
            // Hyprland does not minimize: those themes keep the window in a separate workspace, and this is how they recognize it.
            readonly property var workspace: minimized ? {id: -98, name: "special:scratch"} : {id: desktop, name: String(desktop)}
            readonly property string place: minimized ? "-98,special:scratch" : desktop + "," + desktop
            readonly property var lastIpcObject: ({
                address: "0x" + address, class: appId, initialClass: appId, title: title, pid: model.AppPid ?? 0,
                at: [model.Geometry?.x ?? 0, model.Geometry?.y ?? 0], size: [model.Geometry?.width ?? 0, model.Geometry?.height ?? 0],
                workspace: workspace, monitor: Math.max(0, Quickshell.screens.indexOf(screens[0] ?? null)),
                floating: true, mapped: true, hidden: minimized, fullscreen: fullscreen ? 2 : 0, focusHistoryID: Math.max(0, root.recent.indexOf(address))
            })
            onActivatedChanged: root.refocus()
            onTitleChanged: if (real) root.renamed(win)
            onPlaceChanged: if (real) root.moved(win)
            onScreenNameChanged: if (real) root.screenMoved(win)
            function at() { return tasks.makeModelIndex(index) }
            function activate() { tasks.requestActivate(at()) }
            function close() { tasks.requestClose(at()) }
            function toggleMinimized() { tasks.requestToggleMinimized(at()) }
            function toDesktop(number) { tasks.requestVirtualDesktops(at(), [root.desktopIds[number - 1]]) }
        }
    }
}
