// Draws the wallpaper on a screen. Follows settings: click on wallpaper, scroll to switch workspace, and desktop icons.
// A theme that draws the whole desktop supplies its own: this one only shows if the user chose another.
import QtQuick
import QtMultimedia
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: root
    required property var nakar
    readonly property string file: nakar.theme.entry && !nakar.wallpaper.chosen ? "" : nakar.wallpaper.file
    readonly property bool moving: nakar.wallpaper.moving
    readonly property var deskPrefs: nakar.prefs.desktop
    signal menu(real x, real y)
    visible: (file !== "" || nakar.theme.hasScene) && !nakar.moments.waiting
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Background
    // on change, the new one fades in over the previous one
    component Plate: Image {
        anchors.fill: parent
        fillMode: Image.PreserveAspectCrop; asynchronous: true; autoTransform: true
        sourceSize.height: root.height * root.devicePixelRatio
    }
    Plate { id: before }
    Plate {
        id: now
        source: root.moving ? root.nakar.wallpaper.still : root.file       // underneath a video, its first frame
        opacity: status === Image.Ready ? 1 : 0
        Behavior on opacity { enabled: root.nakar.prefs.animations && root.nakar.quality !== "light"; NumberAnimation { duration: 500; onRunningChanged: if (!running && now.opacity === 1) before.source = now.source } }
    }
    Loader {
        anchors.fill: parent
        // A simple computer keeps still, unless a moving one was picked on purpose
        active: root.moving && root.visible && (root.nakar.quality !== "light" || !root.nakar.lightChosen && root.nakar.wallpaper.chosen !== "")
        sourceComponent: Video {
            source: root.file
            fillMode: VideoOutput.PreserveAspectCrop; loops: MediaPlayer.Infinite; muted: true
            onErrorOccurred: (code, text) => console.warn("Background:", text)
            // Not decoded while nobody can see it, or to save battery
            readonly property bool held: root.nakar.effort.resting || root.nakar.effort.hidden(root.screen)
            function follow() { if (held) pause(); else play() }
            onHeldChanged: follow()
            Component.onCompleted: follow()
            onSourceChanged: follow()      // changing the video leaves it paused
        }
    }

    // What the theme draws over the wallpaper and under everything else (`views.scene`): it takes no clicks
    Loader {
        anchors.fill: parent
        active: root.nakar.theme.hasScene && !root.nakar.theme.entry
        sourceComponent: Component { View { slot: "scene"; nakar: root.nakar; enabled: false } }
    }

    property double lastWheelAt: 0
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.RightButton
        onClicked: e => {
            const act = root.deskPrefs.clickAction
            if (act === "menu") root.menu(e.x, e.y)
            else if (act === "launcher") root.nakar.toggleLauncher()
        }
        onWheel: w => {
            if (!root.deskPrefs.wheelSwitchDesktop) return
            const nowMs = Date.now()
            if (nowMs - root.lastWheelAt < 180) return
            const list = root.nakar.desktops.list
            if (!list || list.length < 2) return
            const curIdx = list.findIndex(d => d.current)
            if (curIdx < 0) return
            const step = w.angleDelta.y > 0 ? -1 : 1
            const nextIdx = (curIdx + step + list.length) % list.length
            root.lastWheelAt = nowMs
            root.nakar.desktops.switchTo(list[nextIdx].id)
        }
    }

    DropArea {
        anchors.fill: parent
        onDropped: drop => {
            if (!drop.hasUrls || !drop.urls.length) return
            const files = drop.urls.map(u => String(u).replace(/^file:\/\//, "")).filter(p => p.startsWith("/"))
            if (!files.length) return
            Quickshell.execDetached([
                "sh", "-c",
                'd=$(command -v xdg-user-dir >/dev/null 2>&1 && xdg-user-dir DESKTOP || true); [ -n "$d" ] && [ "$d" != "$HOME" ] || d="$HOME/Escritorio"; mkdir -p "$d"; for f in "$@"; do cp -a -- "$f" "$d/"; done',
                "sh"
            ].concat(files))
        }
    }

    Loader {
        anchors.fill: parent
        active: root.deskPrefs.showIcons && !root.nakar.theme.entry
        sourceComponent: Component { DesktopIcons { nakar: root.nakar } }
    }
    Item {
        anchors.fill: parent
        PointHandler { acceptedButtons: Qt.AllButtons; onActiveChanged: if (active) root.nakar.pressed("wallpaper", null, point.scenePressPosition) }
    }
}
