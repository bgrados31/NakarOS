// The window bar: launcher, pinned apps in place, and the other open ones behind, one per app.
// The glass rises into a wave under the active one; hovering reveals its windows and right-clicking opens its menu.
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
    property Item chosen: null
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
    focus: true
    Keys.onPressed: e => { if (!menu.visible) return; e.accepted = true; if (e.key === Qt.Key_Down) menu.step(1); else if (e.key === Qt.Key_Up) menu.step(-1); else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) menu.activate(); else menu.close() }

    readonly property var places: ({bar: bar, start: house})        // what the intro shows
    property Region hit: menu.visible ? all : exact
    Region { id: all; item: root }
    Region { id: exact; Region { item: bar } Region { item: cloud.width > 60 ? cloud : null } Region { item: cloud.width > 60 ? bridge : null } }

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

    Crystal {
        width: parent.width; height: cloud.height > 0 ? parent.height : 120; anchors.bottom: parent.bottom
        nakar: root.nakar; screen: root.QsWindow.window?.screen
        origin: Qt.point(0, (screen?.height ?? 0) - height)
        drops: [bar2, wave2, cloud2]
        melt: 34
        tint: Qt.alpha(root.c.surface, root.solidBg ? 1.0 : root.nakar.wallpaper.fog(cloud.height > 0 ? .62 : .42))
        // the glass is measured from its corner: copies in its coordinates
        readonly property real raises: root.height - height
        component Copy: Item { property Item source; x: source.x; y: source.y - parent.raises; width: source.width; height: source.height; visible: source.visible; readonly property real radius: source.radius }
        Copy { id: bar2; source: bar }
        Copy { id: wave2; source: wave }
        Copy { id: cloud2; source: cloud }
    }
    Droplet {
        id: wave
        nakar: root.nakar
        readonly property bool has: root.chosen !== null && root.nakar.quality !== "light"
        width: has ? 46 : 0; height: has ? 26 : 0; radius: 13
        x: has ? bar.x + row.x + root.chosen.x + (root.chosen.width - width) / 2 : bar.x + bar.width / 2
        y: bar.y - (has ? 7 : -10)
    }

    // ── the windows of the inspected item ──
    Item { id: bridge; x: cloud.x; width: cloud.width; y: cloud.y + cloud.height; height: bar.y - y }
    Droplet {
        id: cloud
        nakar: root.nakar
        readonly property bool outside: root.previews.length > 0 && !menu.visible && root.carried === ""
        readonly property real center: root.gazeOf ? bar.x + row.x + root.gazeOf.x + root.gazeOf.width / 2 : root.width / 2
        readonly property real wants: Math.min(root.width - 24, strips.implicitWidth + 20)
        width: outside ? wants : 40; height: outside ? strips.implicitHeight + 20 : 0; radius: 26
        x: Math.max(12, Math.min(root.width - width - 12, center - width / 2)); y: bar.y - (outside ? height + 14 : -10)
        visible: height > 0
        HoverHandler { onHoveredChanged: if (hovered) hides.stop(); else hides.restart() }
        Flow {
            id: strips
            x: 10; y: 10; spacing: 8
            readonly property int n: Math.min(root.previews.length, Math.max(1, Math.floor((root.width - 44) / 228)))
            width: n * 220 + (n - 1) * 8; opacity: cloud.outside ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            Repeater {
                model: root.previews.slice(0, 9)
                Item {
                    id: strip
                    required property var modelData
                    width: 220; height: preview.has ? 164 : 46
                    Rectangle { anchors.fill: parent; radius: 18; color: Theme.fade(Theme.panel, zoneT.containsMouse ? .85 : strip.modelData.active ? .62 : .34); Behavior on color { ColorAnimation { duration: 110 } } }
                    Item {
                        width: parent.width; height: 46
                        Kirigami.Icon { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: strip.modelData.icon }
                        Say { x: 42; width: parent.width - 84; anchors.verticalCenter: parent.verticalCenter; size: 13; text: strip.modelData.title }
                    }
                    Rectangle {
                        visible: preview.has
                        x: 8; y: 42; width: parent.width - 16; height: 114; radius: 12; clip: true; color: Theme.creamA(.08)
                        Loader {
                            id: preview
                            readonly property bool has: status === Loader.Ready && !!item && item.has
                            anchors.fill: parent
                            active: cloud.outside && root.nakar.quality !== "light"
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
                    onChosenChanged: mark()
                    readonly property bool opening: i.opening
                    onOpeningChanged: if (opening && !Theme.plain && !jump.running) jump.start()
                    Component.onCompleted: { mark(); if (opening && !Theme.plain) jump.start() }
                    Component.onDestruction: if (root.chosen === app) root.chosen = null
                    function mark() { if (chosen) root.chosen = app; else if (root.chosen === app) root.chosen = null }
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
                    Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(1); opacity: zone.pressed || app.carrying ? .2 : zone.containsMouse ? .12 : app.chosen && root.nakar.quality === "light" ? .12 : 0; Behavior on opacity { NumberAnimation { duration: 120 } } }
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
