// Three islands at the top. Each grows and opens into its own view: the active window, the day and notifications, and control center.
// New notifications hang off the center like a droplet.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre
import Nakar.Panels
import Nakar.Nako
import org.kde.kirigami as Kirigami

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    readonly property var s: nakar.system
    readonly property var zones: nakar.prefs.bar.zones
    readonly property bool solidBg: !nakar.prefs.transparency
    readonly property bool animOn: nakar.prefs.animations && nakar.quality !== "light"
    readonly property real fontScale: nakar.prefs.fontScale
    readonly property string noticePos: nakar.notices.position
    function runZone(act) {
        if (!act || act === "nothing") return
        if (act === "start") nakar.toggleLauncher()
        else nakar.show(act)
    }
    readonly property string panel: nakar.panel
    // With a window that fills the screen, the islands lose their glass and rest on a strip of its color, as if the bar were part of it
    readonly property var slot: root.QsWindow.window
    readonly property bool merged: slot?.blended === true
    readonly property int lift: merged ? 8 : 0
    readonly property var filling: slot?.filling ?? null
    readonly property color ink: merged && filling ? filling.ink : c.text              // letters that are read on that window
    readonly property color inkLow: merged ? Qt.alpha(ink, .7) : Theme.muted
    // A window without a bar of its own has it here: its title on the left, its buttons on the right
    readonly property bool titled: merged && filling?.titled === true
    readonly property bool open: panel !== ""
    readonly property bool dueToRing: s.media.present && s.media.playing
    readonly property bool inCenter: open && panel !== "control" && panel !== "window"
    readonly property var keys: open && panel !== "window" || answering ? true : !nako.writing ? false : nakoTake.running ? "now" : "click"
    Timer { id: nakoTake; interval: 700; running: nako.writing }      // keyboard goes to it when opened; after that, clicking outside takes it away
    property bool answering: false     // currently typing a reply to a notification
    readonly property real wide: width
    Kirigami.Theme.inherit: false; Kirigami.Theme.textColor: c.text
    // Vivid colors only notify: each event has its own
    readonly property var signals: ({sound: c.text, brightness: "#e8a33d", charge: nakar.mode.dark ? "#3ecf83" : "#1f9d57", network: nakar.mode.dark ? "#4db1ff" : "#0a7fd1", music: c.accent, error: "#e5484d"})

    property var occurrence: null       // {family, icon, words, level}
    property var told: null             // the last one: it stays written while its island closes
    onOccurrenceChanged: if (occurrence) told = occurrence
    property bool ready: false
    function notifies(family, icon, words, level) {
        if (!ready || open) return
        nako.react(family)
        if (nako.open) return
        occurrence = {family: family, icon: icon, words: words, level: level ?? -1}
        end.restart()
    }
    Timer { interval: 1500; running: true; onTriggered: root.ready = true }
    Timer { id: end; interval: 2600; onTriggered: root.occurrence = null }
    Connections {
        target: root.s.sound
        function onVolumeChanged() { root.notifies("sound", "speaker", qsTr("%1%").arg(Math.round(root.s.sound.volume * 100)), root.s.sound.volume) }
        function onMutedChanged() { root.notifies("sound", root.s.sound.muted ? "mute" : "speaker", root.s.sound.muted ? qsTr("Muted") : qsTr("With audio")) }
        function onMicMutedChanged() { root.notifies("sound", root.s.sound.micMuted ? "micoff" : "mic", root.s.sound.micMuted ? qsTr("Microphone muted") : qsTr("Microphone unmuted")) }
    }
    Connections { target: root.s.brightness; function onLevelChanged() { root.notifies("brightness", "sun", qsTr("%1%").arg(Math.round(root.s.brightness.level * 100)), root.s.brightness.level) } }
    Connections { target: root.s.battery; function onChargingChanged() { root.notifies("load", "bolt", root.s.battery.charging ? qsTr("Charging, %1%").arg(Math.round(root.s.battery.level * 100)) : qsTr("On battery"), root.s.battery.level) } }
    Connections { target: root.s.network; function onConnectedChanged() { root.notifies("red", root.s.network.connected ? "wifi" : "wifiOff", root.s.network.connected ? root.s.network.name || qsTr("Connected", "device") : qsTr("Not connected")) } }
    Connections { target: root.s.media; function onTitleChanged() { if (root.s.media.present && root.s.media.playing) root.notifies("music", "music", root.s.media.title) } }
    Connections { target: root.s; function onSaid(text) { root.notifies("error", "info", text) } }

    focus: true
    Keys.onEscapePressed: nakar.panel = ""
    onPanelChanged: { occurrence = null; if (panel !== "") forceActiveFocus() }

    readonly property var places: ({center: center, control: right, window: left})      // what the intro shows
    property Region hit: open ? all : islands
    Region { id: all; item: root }
    Region { id: islands; Region { item: root.titled ? strip : null } Region { item: left } Region { item: center } Region { item: right } Region { item: controls } Region { item: fallen } }
    MouseArea { anchors.fill: parent; enabled: root.open; onClicked: root.nakar.panel = "" }

    Rectangle {
        id: strip
        property color ground: root.slot?.filling?.color ?? root.c.surface
        property color last: ground
        onGroundChanged: if (root.merged) last = ground
        width: parent.width; height: root.slot?.slim ?? 36; color: last
        Image { anchors.fill: parent; source: root.filling?.line ?? ""; fillMode: Image.Stretch; visible: status === Image.Ready; smooth: false }      // a sidebar or a gradient go on upward
        MouseArea {      // as the title bar of any window
            property real from: 0
            anchors.fill: parent; enabled: root.titled; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            onPressed: ev => { from = ev.y; if (ev.button === Qt.RightButton) root.nakar.windows.menu(root.filling.uuid); else root.nakar.windows.activate(root.filling.row) }
            onDoubleClicked: ev => { if (ev.button === Qt.LeftButton) root.nakar.windows.toggleMaximized(root.filling.row) }
            onPositionChanged: ev => { if (pressedButtons & Qt.LeftButton && ev.y - from > 48) { from = 1e9; root.nakar.windows.toggleMaximized(root.filling.row) } }
        }
        opacity: root.merged ? 1 : 0; visible: opacity > 0
        Behavior on opacity { enabled: root.animOn; NumberAnimation { duration: 160 } }
        Behavior on color { enabled: root.animOn && strip.opacity === 1; ColorAnimation { duration: 160 } }
    }
    Crystal {
        // the glass is only drawn as far as the open area reaches
        width: parent.width; height: root.open || fallen.height > 0 ? parent.height : Math.max(130, center.height + 50)
        nakar: root.nakar; screen: root.QsWindow.window?.screen
        drops: [center, loose, left, right, fallen]
        tint: Qt.alpha(root.c.surface, root.solidBg ? 1.0 : root.nakar.wallpaper.fog(root.open ? .66 : root.nakar.notices.fresh.length ? .56 : .3))
        Behavior on tint { enabled: root.animOn; ColorAnimation { duration: 260 } }
    }

    // ── the active window ──
    Droplet {
        id: left
        nakar: root.nakar
        readonly property bool its: root.panel === "window"
        readonly property string title: root.titled ? root.filling.title : root.nakar.windows.activeTitle
        x: root.merged && !its ? 4 : 14; y: 8 - root.lift; bare: root.merged && !its
        width: its ? 336 : !title ? 0 : Math.min(head.implicitWidth + 28, Math.max(120, root.width / 2 - center.width / 2 - 60)); height: its ? leftSheet.tall + 32 : 36
        radius: its ? 30 : 18
        visible: title !== "" || its || width > 1
        opacity: title !== "" || its ? 1 : 0
        Row {
            id: head
            x: 12; height: 36; spacing: 9
            opacity: left.its ? 0 : 1
            Behavior on opacity { NumberAnimation { duration: 140 } }
            Kirigami.Icon { width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter; source: root.titled ? root.filling.icon : root.nakar.windows.activeIcon; visible: valid }
            Say { anchors.verticalCenter: parent.verticalCenter; text: left.title; color: root.ink; opacity: !root.titled || root.filling.active ? 1 : .6; width: Math.min(implicitWidth, root.width < 900 ? 130 : root.titled ? Math.max(280, root.width / 2 - center.width / 2 - 120) : 280) }
        }
        MouseArea { anchors.fill: parent; enabled: !left.its && root.zones.left !== "nothing"; cursorShape: Qt.PointingHandCursor; onClicked: root.runZone(root.zones.left) }
        PanelSheet { id: leftSheet; open: left.its; wide: 304; piece: Component { WindowPanel { nakar: root.nakar } } }
    }

    Droplet {
        id: loose      // detaches from the center while a signal lasts
        nakar: root.nakar
        bare: root.merged
        // One movement for everything: it comes out sideways, always at the height of the bar, and never away from the edge it hangs from
        glides: false; slides: false
        property real out: root.occurrence !== null && !root.open ? 1 : 0
        Behavior on out { enabled: !loose.still; SpringAnimation { spring: 4.2; damping: .42; epsilon: .004 } }
        width: 40 * Math.max(0, out); height: width
        x: center.x + center.width / 2 + (center.width / 2 + 7) * out
        anchors { verticalCenter: parent.top; verticalCenterOffset: 26 - root.lift; alignWhenCentered: false }
        VIcon { anchors.centerIn: parent; size: 20; name: root.told?.icon ?? "info"; color: root.signals[root.told?.family] && root.told.family !== "sound" ? root.signals[root.told.family] : root.ink; opacity: Math.max(0, Math.min(1, loose.out * 2 - 1)) }
    }

    // ── the day, notifications, and what is happening ──
    Droplet {
        id: center
        nakar: root.nakar
        readonly property real measure: root.panel === "today" ? Math.min(760, root.wide - 40) : root.panel === "background" ? Math.min(720, root.wide - 40) : root.panel === "clipboard" || root.panel === "emojis" ? 480 : root.panel === "letter" || root.panel === "project" ? Math.min(600, root.wide - 40) : root.panel === "nook" ? Math.min(640, root.wide - 40) : root.panel === "session" ? Math.min(560, root.wide - 40) : 420
        anchors.horizontalCenter: parent.horizontalCenter
        visible: !right.its || root.width / 2 > 400 + 14 + rest.implicitWidth / 2 + 30
        y: 6 - root.lift
        bare: root.merged && !root.inCenter && !nako.open
        width: root.inCenter ? measure : nako.open ? Math.min(nako.wide, root.wide - 40) : root.occurrence ? Math.max(220, Math.min(notice.implicitWidth + 44, 380)) : rest.implicitWidth + 36
        height: root.inCenter ? Math.min(centerSheet.tall + 40, root.height - 90) : nako.open ? nako.high : 40
        radius: root.inCenter ? 34 : nako.open ? 30 : 20
        Behavior on radius { NumberAnimation { duration: 200 } }
        Row {
            id: rest
            anchors.horizontalCenter: parent.horizontalCenter; height: 40; spacing: 12
            opacity: !root.inCenter && !root.occurrence && !nako.open ? 1 : 0; visible: opacity > 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            Item { width: nako.room - 4; height: 40; visible: nako.room > 0 }
            Row {
                visible: root.dueToRing; spacing: 3; anchors.verticalCenter: parent.verticalCenter
                Repeater { model: [9, 15, 11]; Rectangle { required property int modelData; width: 3; height: modelData; radius: 1.5; color: root.signals.music; anchors.verticalCenter: parent.verticalCenter } }
            }
            Say { visible: root.width > 640; anchors.verticalCenter: parent.verticalCenter; color: root.inkLow; text: root.nakar.mascot.focus.on || root.nakar.mascot.focus.resting ? root.nakar.mascot.focus.say() : Qt.locale().toString(root.nakar.clock.date, qsTr("ddd, MMM d")).replace(/\./g, "") }
            Say { anchors.verticalCenter: parent.verticalCenter; title: true; size: Math.round(19 * root.fontScale); color: root.ink; text: LocalTime.time(root.nakar.clock.date) }
            Rectangle { visible: root.nakar.notices.unseen > 0 && !root.nakar.notices.quiet; width: 8; height: 8; radius: 4; color: root.c.accent; anchors.verticalCenter: parent.verticalCenter }
            VIcon { visible: root.nakar.notices.quiet; name: "belloff"; size: 16; color: root.inkLow; anchors.verticalCenter: parent.verticalCenter }
        }
        Row {
            id: notice
            anchors.horizontalCenter: parent.horizontalCenter; height: 40; spacing: 12
            opacity: root.occurrence && !root.inCenter && !nako.open ? 1 : 0; visible: opacity > 0
            Behavior on opacity { NumberAnimation { duration: 180 } }
            Item { width: nako.room - 4; height: 40; visible: nako.room > 0 }
            Say { color: root.ink; text: root.told?.words ?? ""; width: Math.min(implicitWidth, 290); anchors.verticalCenter: parent.verticalCenter }
            Rectangle {
                visible: (root.told?.level ?? -1) >= 0; width: 110; height: 6; radius: 3; color: Qt.alpha(root.ink, .18); anchors.verticalCenter: parent.verticalCenter
                Rectangle { width: parent.width * Math.max(0, root.told?.level ?? 0); height: 6; radius: 3; color: root.signals[root.told?.family] && root.told.family !== "sound" ? root.signals[root.told.family] : root.ink }
            }
        }
        MouseArea { anchors.fill: parent; enabled: !root.inCenter && !nako.open && root.zones.center !== "nothing"; cursorShape: Qt.PointingHandCursor; onClicked: root.runZone(root.zones.center) }
        Scene {
            id: nako
            anchors.fill: parent
            nakar: root.nakar; restX: (root.occurrence ? notice.x : rest.x) - 4
            opacity: root.inCenter ? 0 : 1; visible: opacity > 0
            Behavior on opacity { NumberAnimation { duration: 120 } }
        }
        PanelSheet {
            id: centerSheet
            open: root.inCenter; wide: center.measure - 40; margin: 20; limit: root.height - 130
            piece: root.panel === "clipboard" ? clipboard : root.panel === "emojis" ? emojis : root.panel === "capture" ? capture : root.panel === "background" ? background : root.panel === "session" ? session : root.panel === "letter" ? letter : root.panel === "nook" ? nook : root.panel === "project" ? project : today
        }
        Component { id: today; Today { nakar: root.nakar } }
        Component { id: clipboard; Clipboard { nakar: root.nakar } }
        Component { id: emojis; Emojis { nakar: root.nakar } }
        Component { id: background; Background { nakar: root.nakar } }
        Component { id: capture; CapturePanel { nakar: root.nakar } }
        Component { id: session; Session { nakar: root.nakar } }
        Component { id: letter; Letter { nakar: root.nakar } }
        Component { id: nook; Nook { nakar: root.nakar } }
        Component { id: project; Project { nakar: root.nakar } }
    }

    // ── popup notifications (obey `notifications.json` -> `position`) ──
    Droplet {
        id: fallen
        nakar: root.nakar
        readonly property var fresh: root.open || root.nakar.launcherOpen ? [] : root.nakar.notices.fresh
        readonly property string pos: root.noticePos
        readonly property real targetW: Math.min(420, root.wide - 32)
        readonly property real targetH: stack.implicitHeight + 16
        width: fresh.length ? targetW : 40; height: fresh.length ? targetH : 0
        x: pos === "topRight" || pos === "bottomRight" ? Math.max(16, root.wide - targetW - 16)
           : pos === "bottomLeft" || pos === "topLeft" ? 16
           : Math.round((root.wide - targetW) / 2)
        y: !fresh.length ? 24
           : (pos === "bottomRight" || pos === "bottomLeft") ? Math.max(56, root.height - targetH - 24)
           : nako.open ? center.y + center.height + 10 : 56
        radius: 28
        Column {
            id: stack
            x: 8; y: 8; width: Math.min(420, root.wide - 24) - 16; spacing: 4
            Repeater { model: fallen.fresh; NoticeCard { required property var modelData; width: stack.width; nakar: root.nakar; it: modelData; brief: true; onWrites: on => root.answering = on } }
        }
        HoverHandler { onHoveredChanged: root.nakar.notices.held = hovered }
        onFreshChanged: if (!fresh.length) root.answering = false
    }

    // ── the buttons of the window that has its bar here ──
    Row {
        id: controls
        anchors { right: parent.right; rightMargin: 6 }
        y: 3; spacing: 4; height: 30; visible: root.titled && !root.open
        component Act: Item {
            id: act
            property string icon: ""
            property string says: ""
            property bool ends: false
            signal done()
            width: 30; height: 30
            Accessible.role: Accessible.Button; Accessible.name: says
            Rectangle { anchors.fill: parent; radius: 10; color: act.ends && touch.containsMouse ? (touch.pressed ? "#a82323" : "#c93a34") : Qt.alpha(root.ink, touch.pressed ? .18 : touch.containsMouse ? .1 : 0) }
            VIcon { anchors.centerIn: parent; size: 17; name: act.icon; color: act.ends && touch.containsMouse ? "#ffffff" : root.ink; opacity: touch.containsMouse || root.filling?.active ? 1 : .6 }
            MouseArea { id: touch; anchors.fill: parent; anchors.topMargin: -3; hoverEnabled: true; onClicked: act.done() }      // up to the very edge of the screen
        }
        Act { icon: "minus"; says: qsTr("Minimize"); onDone: root.nakar.windows.minimize(root.filling.row) }
        Act { icon: "unmax"; says: qsTr("Restore"); onDone: root.nakar.windows.toggleMaximized(root.filling.row) }
        Act { icon: "close"; ends: true; says: qsTr("Close"); onDone: root.nakar.windows.close(root.filling.row) }
    }

    // ── computer status and control center ──
    Droplet {
        id: right
        nakar: root.nakar
        readonly property bool its: root.panel === "control"
        visible: !root.inCenter || root.width / 2 - center.measure / 2 > rightRow.implicitWidth + 60       // what is open in the center does not overlap it
        anchors { right: parent.right; rightMargin: root.titled ? controls.width + 10 : 14 }
        bare: root.merged && !its
        y: 8 - root.lift; height: its ? Math.min(rightSheet.tall + 32, root.height - 90) : 36; width: its ? 400 : rightRow.implicitWidth + 28
        radius: its ? 34 : 18
        Behavior on radius { NumberAnimation { duration: 200 } }
        MouseArea { anchors.fill: parent; enabled: !right.its && root.zones.right !== "nothing"; cursorShape: Qt.PointingHandCursor; onClicked: root.runZone(root.zones.right); onWheel: w => root.s.sound.setVolume(root.s.sound.volume + Math.sign(w.angleDelta.y) * .05) }
        Row {
            id: rightRow
            anchors { right: parent.right; rightMargin: 14 }
            height: 36; spacing: 12
            opacity: right.its ? 0 : 1; visible: opacity > 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            Row {
                visible: residents.count > 0; anchors.verticalCenter: parent.verticalCenter; spacing: 2
                Repeater { id: residents; model: root.width > 800 ? root.s.tray.slice(0, 5) : []; Resident { required property var modelData; nakar: root.nakar; item: modelData } }      // apps still running in the background
            }
            VIcon { size: 19; anchors.verticalCenter: parent.verticalCenter; visible: root.s.sound.micBusy || (root.s.sound.micPresent && root.s.sound.micMuted); name: root.s.sound.micMuted ? "micoff" : "mic"; color: root.s.sound.micMuted ? root.signals.error : root.signals.music }
            VIcon { size: 19; anchors.verticalCenter: parent.verticalCenter; visible: root.s.bluetooth.present && root.s.bluetooth.connected.length > 0; name: "bluetooth"; color: root.ink }
            VIcon { size: 19; anchors.verticalCenter: parent.verticalCenter; visible: root.s.network.present; name: root.s.network.wired ? "cable" : root.s.network.connected ? "wifi" : "wifiOff"; color: root.ink }
            VIcon { size: 19; anchors.verticalCenter: parent.verticalCenter; visible: root.s.sound.present; name: root.s.sound.muted ? "mute" : "speaker"; color: root.ink }
            Row {       // the battery is a small glass slider
                visible: root.s.battery.present; spacing: 7; anchors.verticalCenter: parent.verticalCenter
                Rectangle {
                    width: 28; height: 14; radius: 7; color: Qt.alpha(root.ink, .20); anchors.verticalCenter: parent.verticalCenter
                    Rectangle { x: 2; y: 2; height: 10; radius: 5; width: Math.max(10, 24 * root.s.battery.level); color: root.s.battery.charging ? root.signals.charge : root.s.battery.level < .2 ? root.signals.error : root.ink }
                }
                Say { color: root.ink; text: qsTr("%1%").arg(Math.round(root.s.battery.level * 100)); anchors.verticalCenter: parent.verticalCenter }
            }
            VIcon { size: 19; anchors.verticalCenter: parent.verticalCenter; visible: !root.s.network.present && !root.s.sound.present && !root.s.battery.present; name: "sliders"; color: root.ink }
        }
        PanelSheet { id: rightSheet; open: right.its; wide: 368; limit: root.height - 122; piece: Component { Control { nakar: root.nakar; signals: root.signals } } }
    }
}
