// The window bar: launcher, pinned apps in place, and the other open ones behind, one per app.
// The active one has a light behind it; hovering reveals its windows on a sheet of their own, and right-clicking opens its menu.
import QtQuick
import Quickshell
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre
import Nakar.Panels

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    readonly property bool solidBg: !nakar.prefs.transparency
    readonly property bool animOn: nakar.prefs.animations && nakar.quality !== "light"
    readonly property bool magnifyOn: nakar.prefs.dock.magnify === true
    property string gaze: ""           // which one's windows are shown
    property Item gazeOf: null
    property string carried: ""          // the one being reordered
    property int gap: -1
    readonly property var previews: gaze ? nakar.apps.info(gaze).windows : []
    readonly property bool fits: width >= 480
    // if there are many, they shrink rather than overflow
    readonly property real step: Math.max(34, Math.min(50, (width - 28 - 16 - 50) / Math.max(1, nakar.apps.dock.length + 1)))
    Kirigami.Theme.inherit: false; Kirigami.Theme.textColor: c.text     // monochrome icons

    readonly property bool keys: menu.visible        // with the menu open, arrows work too
    function dismiss() { menu.close(); hushes() }        // a click somewhere else
    focus: true
    Keys.onPressed: e => { if (!menu.visible) return; e.accepted = true; if (e.key === Qt.Key_Down) menu.step(1); else if (e.key === Qt.Key_Up) menu.step(-1); else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) menu.activate(); else if (e.key === Qt.Key_Escape) menu.close() }

    readonly property var places: ({bar: bar, start: house})        // what the intro shows
    property Region hit: menu.visible ? all : exact
    Region { id: all; item: root }
    Region { id: exact; Region { item: bar } Region { item: cloud.outside ? cloud : null } Region { item: cloud.outside ? bridge : null } }

    function looks(id, de) { peeks.id_ = id; peeks.de = de; if (!id) { peeks.stop(); hides.restart() } else { hides.stop(); if (gaze) { gaze = id; gazeOf = de } else peeks.restart() } }
    function hushes() { peeks.stop(); hides.stop(); gaze = "" }
    Connections {
        target: root.nakar
        function onSwitcherOpenChanged() { if (root.nakar.switcherOpen) root.hushes() }
        function onOverviewOpenChanged() { if (root.nakar.overviewOpen) root.hushes() }
        function onLauncherOpenChanged() { if (root.nakar.launcherOpen) root.hushes() }
        function onPanelOpenChanged() { if (root.nakar.panelOpen) root.hushes() }
    }
    Timer { id: peeks; property string id_; property Item de; interval: 420; onTriggered: if (!menu.visible && !root.carried) { root.gazeOf = de; root.gaze = id_ } }
    Timer { id: hides; interval: 260; onTriggered: root.gaze = "" }

    // Two sheets apart: what is shown of an app never melts with the bar it comes from
    component Copy: Item { property Item source; property real raises: 0; x: source.x; y: source.y - raises; width: source.width; height: source.height; visible: source.visible; readonly property real radius: source.radius }
    Crystal {
        id: ground
        width: parent.width; height: 120; anchors.bottom: parent.bottom
        nakar: root.nakar; screen: root.QsWindow.window?.screen
        origin: Qt.point(0, (screen?.height ?? 0) - height)
        drops: [bar2]
        tint: Qt.alpha(root.c.surface, root.solidBg ? 1.0 : root.nakar.wallpaper.fog(.42))
        Copy { id: bar2; source: bar; raises: root.height - ground.height }
    }
    Crystal {
        id: air
        visible: cloud.opacity > 0; opacity: cloud.opacity
        width: parent.width; height: Math.max(0, root.height - 60)
        nakar: root.nakar; screen: root.QsWindow.window?.screen
        origin: Qt.point(0, (screen?.height ?? 0) - root.height)
        drops: [cloud2]
        tint: Qt.alpha(root.c.surface, root.solidBg ? 1.0 : root.nakar.wallpaper.fog(.62))
        Copy { id: cloud2; source: cloud }
        transform: Translate { y: cloud.rests }
    }

    // ── the windows of the inspected item ──
    Item { id: bridge; x: cloud.x; width: cloud.width; y: cloud.y + cloud.height; height: bar.y - y }
    Item {
        id: cloud
        readonly property bool outside: root.previews.length > 0 && !menu.visible && root.carried === ""
        // It appears where it belongs, already with its size: only from one app to the next does it slide. What it showed stays while it leaves
        property bool there: false
        property var kept: []
        property real middle: 0
        function takes() { if (!outside) return; kept = root.previews.slice(0, 9); middle = Qt.binding(() => bar.x + row.x + (root.gazeOf ?? house).x + (root.gazeOf ?? house).width / 2) }
        onOutsideChanged: { there = false; if (outside) { takes(); Qt.callLater(() => { there = outside }) } }
        Connections { target: root; function onPreviewsChanged() { cloud.takes() } function onGazeOfChanged() { if (root.gazeOf) cloud.takes() } }
        width: Math.min(root.width - 24, strips.width + 20); height: strips.implicitHeight + 20
        x: Math.max(12, Math.min(root.width - width - 12, middle - width / 2)); y: bar.y - height - 12
        readonly property real radius: 26
        clip: true
        component Slide: NumberAnimation { duration: 200; easing.type: Easing.OutCubic }
        Behavior on width { enabled: cloud.there && root.animOn; Slide {} }
        Behavior on x { enabled: cloud.there && root.animOn; Slide {} }
        opacity: outside ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: !root.animOn ? 0 : cloud.outside ? 140 : 100 } }
        readonly property real rests: root.animOn ? (1 - opacity) * 6 : 0          // it only settles, a few pixels
        transform: Translate { y: cloud.rests }
        visible: opacity > 0
        HoverHandler { onHoveredChanged: if (hovered) hides.stop(); else hides.restart() }
        Flow {
            id: strips
            x: 10; y: 10; spacing: 8
            readonly property int n: Math.min(cloud.kept.length, Math.max(1, Math.floor((root.width - 44) / 228)))
            width: n * 220 + (n - 1) * 8
            Repeater {
                model: cloud.kept
                Item {
                    id: strip
                    required property var modelData
                    width: 220; height: pictured ? 164 : 46
                    readonly property bool pictured: root.nakar.quality !== "light" && !!root.nakar.windows.thumb       // its place is kept from the start
                    Rectangle { anchors.fill: parent; radius: 18; color: Theme.fade(Theme.panel, zoneT.containsMouse ? .85 : strip.modelData.active ? .62 : .34); Behavior on color { ColorAnimation { duration: 110 } } }
                    Item {
                        width: parent.width; height: 46
                        Kirigami.Icon { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: strip.modelData.icon }
                        Say { x: 42; width: parent.width - 84; anchors.verticalCenter: parent.verticalCenter; size: 13; text: strip.modelData.title }
                    }
                    Rectangle {
                        visible: strip.pictured
                        x: 8; y: 42; width: parent.width - 16; height: 114; radius: 12; clip: true; color: Theme.creamA(.08)
                        Loader {
                            id: preview
                            readonly property bool has: status === Loader.Ready && !!item && item.has
                            anchors.fill: parent
                            active: cloud.visible && root.nakar.quality !== "light"
                            source: active && root.nakar.windows.thumb ? root.nakar.windows.thumb : ""
                            onLoaded: {
                                item.nakar = root.nakar
                                item.uuid = Qt.binding(() => strip.modelData.uuid)
                                item.active = Qt.binding(() => cloud.outside)
                            }
                        }
                    }
                    MouseArea { id: zoneT; anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.MiddleButton; cursorShape: Qt.PointingHandCursor; onClicked: e => { if (e.button === Qt.MiddleButton) root.nakar.windows.close(strip.modelData.row); else { root.nakar.windows.activate(strip.modelData.row); root.hushes() } } }
                    RoundButton { anchors { right: parent.right; rightMargin: 7 } y: 7; size: 32; icon: "close"; danger: true; opacity: zoneT.containsMouse || hot ? 1 : .45; onClicked: root.nakar.windows.close(strip.modelData.row) }
                }
            }
        }
    }

    Droplet {
        id: bar
        nakar: root.nakar
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.height - height - 12
        height: 60; radius: 24
        width: Math.min(row.width + 16, root.width - 28)
        Item {
            id: row
            x: 8; anchors.verticalCenter: parent.verticalCenter; height: 48; width: 50 + root.step * root.nakar.apps.dock.length
            Item {     // Inicio
                id: house
                width: 46; height: 46; y: 1
                Accessible.role: Accessible.Button; Accessible.name: "Start"
                Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(1); opacity: zoneI.pressed || root.nakar.launcherOpen ? .2 : zoneI.containsMouse ? .12 : 0; Behavior on opacity { NumberAnimation { duration: 120 } } }
                Image { anchors.centerIn: parent; width: 32; height: 32; sourceSize { width: 64; height: 64 } source: "symbol.svg" }
                MouseArea { id: zoneI; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.hushes(); root.nakar.toggleLauncher() } }
            }
            Repeater {
                model: ScriptModel { values: root.nakar.apps.dock }
                Item {
                    id: app
                    required property string modelData
                    required property int index
                    readonly property var i: root.nakar.apps.info(modelData)
                    readonly property bool chosen: i.active
                    readonly property bool carrying: root.carried === modelData
                    readonly property int worn: {      // while dragging one, the others make room for it
                        if (root.gap < 0 || carrying) return index
                        const de = root.nakar.apps.dock.indexOf(root.carried)
                        return index > de && index <= root.gap ? index - 1 : index < de && index >= root.gap ? index + 1 : index
                    }
                    readonly property bool opening: i.opening
                    onOpeningChanged: if (opening && !Theme.plain && !jump.running) jump.start()
                    Component.onCompleted: if (opening && !Theme.plain) jump.start()
                    function presses() {
                        const w = i.windows
                        root.hushes()
                        if (!w.length) root.nakar.apps.launch(i.app)
                        else if (w.length === 1) root.nakar.windows.toggle(w[0].row)
                        else { const a = w.findIndex(x => x.active); root.nakar.windows.activate(w[(a + 1) % w.length].row) }      // with several, it cycles
                    }
                    x: carrying ? zone.carries : 50 + worn * root.step; z: carrying ? 2 : 0; y: 1
                    width: root.step - 4; height: 46
                    Behavior on x { enabled: !app.carrying && !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                    Accessible.role: Accessible.Button; Accessible.name: i.name
                    Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(1); opacity: zone.pressed || app.carrying ? .24 : zone.containsMouse ? .18 : app.chosen ? .14 : 0; Behavior on opacity { NumberAnimation { duration: 120 } } }
                    Kirigami.Icon {
                        id: icon
                        anchors.horizontalCenter: parent.horizontalCenter; y: app.i.windows.length ? 5 : 7; width: Math.min(32, app.width - 4); height: width; source: app.i.icon; fallback: "application-x-executable"
                        scale: root.magnifyOn && zone.containsMouse ? 1.18 : 1.0
                        Behavior on scale { enabled: root.animOn; NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
                        Behavior on y { enabled: root.animOn && !Theme.plain; NumberAnimation { duration: 160 } }
                        transform: Translate { id: boot }
                        // it hops while it opens: whole hops, so that it never stops halfway
                        SequentialAnimation {
                            id: jump
                            running: false
                            NumberAnimation { target: boot; property: "y"; to: Theme.plain ? 0 : -9; duration: 170; easing.type: Easing.OutQuad }
                            NumberAnimation { target: boot; property: "y"; to: 0; duration: 200; easing.type: Easing.InQuad }
                            PauseAnimation { duration: 90 }
                            onFinished: if (app.i.opening) start()
                        }
                        opacity: app.i.opening && Theme.plain ? .5 : 1
                    }
                    Row {       // a dot per window, elongated on the active one
                        anchors.horizontalCenter: parent.horizontalCenter; y: 40; spacing: 3
                        Repeater { model: Math.min(3, app.i.windows.length); Rectangle { required property int index; width: app.chosen && index === 0 ? 14 : 4; height: 4; radius: 2; color: app.i.waiting || app.chosen ? Theme.red : Theme.creamA(.5); Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 160 } } } }
                    }
                    MouseArea {
                        id: zone
                        property real carries: 0
                        property real from: 0
                        anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
                        cursorShape: app.carrying ? Qt.ClosedHandCursor : Qt.PointingHandCursor
                        onContainsMouseChanged: root.looks(containsMouse ? app.modelData : "", app)
                        onPressed: e => from = e.x
                        onPositionChanged: e => {
                            if (!(pressedButtons & Qt.LeftButton) || !app.i.pinned) return
                            if (!app.carrying && Math.abs(e.x - from) < 8) return
                            const p = mapToItem(row, e.x, 0)
                            root.hushes(); carries = Math.max(50, Math.min(50 + (root.nakar.apps.pinned.length - 1) * root.step, p.x - from)); root.carried = app.modelData
                            root.gap = Math.round((carries - 50) / root.step)
                        }
                        onReleased: { if (!app.carrying) return; const a = root.gap; root.carried = ""; root.gap = -1; root.nakar.apps.movePin(app.modelData, a); dropped = true }
                        property bool dropped: false
                        onClicked: e => {
                            if (dropped) { dropped = false; return }
                            if (e.button === Qt.RightButton) { root.hushes(); const p = mapToItem(menu, 0, 0); menu.to(app.modelData, p.x + width / 2 - 132, bar.y - 12 - 400) ; menu.envelope(bar.y - 10); root.forceActiveFocus() }
                            else if (e.button === Qt.MiddleButton) { if (app.i.app) root.nakar.apps.launch(app.i.app) }     // another window
                            else app.presses()
                        }
                    }
                    DropArea {
                        anchors.fill: parent
                        onDropped: drop => {
                            if (!drop.hasUrls || !drop.urls.length) return
                            const files = drop.urls.map(u => String(u).replace(/^file:\/\//, "")).filter(p => p.startsWith("/"))
                            if (!files.length) return
                            const id = app.modelData
                            Quickshell.execDetached([
                                "sh", "-c",
                                'app="$1"; shift; if command -v gtk-launch >/dev/null 2>&1; then gtk-launch "$app" "$@"; else xdg-open "$1"; fi',
                                "sh", id
                            ].concat(files))
                        }
                    }
                    Tip { shown: zone.containsMouse && !app.i.windows.length && root.carried === "" && !menu.visible; side: "above"; text: app.i.name }
                }
            }
        }
    }
    MenuApp {
        id: menu
        nakar: root.nakar
        function envelope(y) { lastY = y - fullH }      // resting on the bar
    }
}
