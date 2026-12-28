// When moving something is not worth it: power saver, low battery, nobody at the computer, or a window covering it all.
// Decorative motion (Nako's idle gestures, video wallpapers, the sea) stops while `resting`; what the user asks for never does.
import QtQuick
import Quickshell
import Quickshell.Wayland

Scope {
    id: root
    required property var system
    required property var windows
    required property var desktops
    readonly property bool saving: system.power.profile === "saver" || system.battery.present && !system.battery.charging && system.battery.level <= .2
    readonly property bool away: idle.isIdle
    readonly property bool covered: windows.list.some(w => w.fullscreen && here(w))
    readonly property bool resting: saving || away || covered
    // Watching a video or in a call does not count as being away
    IdleMonitor { id: idle; timeout: 120; respectInhibitors: true }
    function here(w) { return !w.minimized && (w.allDesktops || !desktops.current || !w.desktops?.length || w.desktops.includes(desktops.current)) }
    // Nothing of the wallpaper shows on this screen
    function hidden(screen) {
        return windows.list.some(w => (w.fullscreen || w.maximized) && here(w) && (!screen || !w.screenGeometry || w.screenGeometry.x === screen.x && w.screenGeometry.y === screen.y))
    }
    // The one that takes up all of this screen, if there is one: the last one used of them
    function filler(screen) {
        return windows.mru.find(w => w.maximized && !w.fullscreen && here(w) && (!screen || !w.screenGeometry || w.screenGeometry.x === screen.x && w.screenGeometry.y === screen.y)) ?? null
    }
    function snapshot() { return {resting: resting, saving: saving, away: away, covered: covered} }
}
