// The launcher without typing: pinned items, most used, and most recently touched. Or all apps in order.
import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    property bool all: false
    property int marked: -1             // with the arrows
    signal menu(string id, var mouse, Item from)
    readonly property var pinned: nakar.apps.pinned
    readonly property var used: nakar.apps.frequent.filter(a => !nakar.apps.isPinned(a.id)).slice(0, columns * (pinned.length > columns ? 1 : 2))
    readonly property var visibles: all ? nakar.apps.all : pinned.concat(used)
    readonly property int columns: Math.max(3, Math.floor(width / 112))
    function moves(dx, dy) {
        if (all) { list.contentY = Math.max(0, Math.min(list.contentHeight - list.height, list.contentY + dy * 120)); return }
        const n = visibles.length; if (!n) return
        if (marked < 0) { marked = 0; return }
        const f = pinned.length, c = columns
        let i = marked + dx
        if (dy > 0) i = marked < f && marked + c >= f ? (used.length ? f + Math.min(marked % c, used.length - 1) : marked) : marked + c
        if (dy < 0) i = marked >= f && marked - f < c ? Math.min(Math.floor((f - 1) / c) * c + (marked - f) % c, f - 1) : marked - c
        if (i >= 0 && i < n) marked = i
    }
    function opens() { if (marked >= 0) launches(visibles[marked]) }
    function launches(app) { nakar.launcherOpen = false; nakar.apps.launch(app) }

    component GroupTitle: Say { title: true; size: 17; height: 40; verticalAlignment: Text.AlignVCenter; leftPadding: 8 }
    component App: Item {
        id: app
        required property var modelData
        property int worn: -1
        width: Math.floor(root.width / root.columns); height: 100
        Accessible.role: Accessible.Button; Accessible.name: modelData.name
        Rectangle { anchors { fill: parent; margins: 3 } radius: 24; color: Theme.fade(Theme.panel, app.worn >= 0 && root.marked === app.worn ? .85 : zone.containsMouse ? .6 : 0); Behavior on color { ColorAnimation { duration: 110 } } }
        Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 14; size: 46; icon: app.modelData.icon || "application-x-executable"; scale: zone.pressed && !Theme.plain ? .9 : 1; Behavior on scale { NumberAnimation { duration: 110 } } }
        Say { y: 68; x: 6; width: parent.width - 12; horizontalAlignment: Text.AlignHCenter; size: 13; text: app.modelData.name }
        MouseArea { id: zone; anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: Qt.PointingHandCursor; onClicked: e => e.button === Qt.RightButton ? root.menu(app.modelData.id, e, app) : root.launches(app.modelData) }
    }

    Flickable {
        id: house
        anchors.fill: parent; clip: true; boundsBehavior: Flickable.StopAtBounds
        contentHeight: things.implicitHeight
        visible: opacity > 0; opacity: root.all ? 0 : 1; x: root.all ? -40 : 0
        Behavior on opacity { NumberAnimation { duration: 160 } }
        Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        Column {
            id: things
            width: parent.width
            Item {
                width: parent.width; height: 40
                GroupTitle { text: qsTr("Pinned") }
                RoundButton { anchors { right: parent.right; verticalCenter: parent.verticalCenter } size: 34; soft: true; label: qsTr("All", "apps"); icon: "grid"; onClicked: root.all = true }
            }
            Say { visible: !root.pinned.length; leftPadding: 8; height: 60; verticalAlignment: Text.AlignVCenter; quiet: true; text: qsTr("Right-click an app to pin it here.") }
            Flow { width: parent.width; Repeater { model: root.pinned; App { required property int index; worn: index } } }
            GroupTitle { visible: root.used.length > 0; text: qsTr("Most used") }
            Flow { width: parent.width; Repeater { model: root.used; App { required property int index; worn: root.pinned.length + index } } }
            GroupTitle { visible: root.premiere; text: qsTr("Getting started") }
            Grid {
                visible: root.premiere
                width: parent.width; columns: root.width > 520 ? 2 : 1
                Repeater {
                    model: root.premiere ? root.steps : []
                    Item {
                        id: step
                        required property var modelData
                        width: parent.width / parent.columns; height: 58
                        Accessible.role: Accessible.Button; Accessible.name: modelData.title
                        Rectangle { anchors { fill: parent; margins: 2 } radius: 20; color: Theme.fade(Theme.panel, zoneP.containsMouse ? .6 : 0); Behavior on color { ColorAnimation { duration: 110 } } }
                        Icon { x: 10; anchors.verticalCenter: parent.verticalCenter; size: 36; icon: step.modelData.icon }
                        Column {
                            anchors { left: parent.left; leftMargin: 58; right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
                            Say { width: parent.width; text: step.modelData.title }
                            Say { width: parent.width; text: step.modelData.detail; quiet: true; size: 12 }
                        }
                        MouseArea { id: zoneP; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { if (step.modelData.tour) root.nakar.tour.start(); else root.nakar.launch(step.modelData.app, step.modelData.where) } }
                    }
                }
            }
            GroupTitle { visible: root.nakar.finder.recent.length > 0; text: qsTr("Recent files") }
            Grid {
                width: parent.width; columns: root.width > 520 ? 2 : 1
                Repeater {
                    model: root.nakar.finder.recent.slice(0, 6)
                    File { required property var modelData; width: parent.width / parent.columns; thing: ({kind: "file", title: modelData.name, detail: root.nakar.finder.where(modelData.dir), path: modelData.path}); onOpened: root.nakar.finder.open(thing); onRevealed: root.nakar.finder.reveal(thing) }
                }
            }
        }
    }
    // A brand-new computer has neither usage nor files: instead, where to start
    readonly property bool premiere: !used.length && nakar.finder.recent.length < 3
    readonly property var steps: [
        {icon: "org.nakar.welcome", title: qsTr("Get to know NakarOS"), detail: qsTr("I'll show you the basics in a minute"), tour: true},
        {icon: "org.nakar.settings", title: qsTr("Make it yours"), detail: qsTr("Wallpaper, colors, and dark mode"), app: "settings", where: "appearance"},
        {icon: "org.nakar.store", title: qsTr("Install your apps"), detail: qsTr("Thousands of apps, no web searching"), app: "store"},
        {icon: "org.nakar.files", title: qsTr("Bring your files"), detail: qsTr("From a USB drive or another disk"), app: "files"}
    ]
    component File: Item {
        id: file
        property var thing
        signal opened()
        signal revealed()
        height: 54
        Rectangle { anchors { fill: parent; margins: 2 } radius: 20; color: Theme.fade(Theme.panel, zoneA.containsMouse ? .6 : 0); Behavior on color { ColorAnimation { duration: 110 } } }
        Icon { x: 10; anchors.verticalCenter: parent.verticalCenter; size: 36; file: parent.thing.path }
        Column {
            anchors { left: parent.left; leftMargin: 58; right: parent.right; rightMargin: 44; verticalCenter: parent.verticalCenter }
            Say { width: parent.width; text: file.thing.title; elide: Text.ElideMiddle }
            Say { width: parent.width; text: file.thing.detail; quiet: true; size: 12 }
        }
        MouseArea { id: zoneA; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: file.opened() }
        RoundButton { anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } size: 32; icon: "folder"; tip: qsTr("Show in folder"); opacity: zoneA.containsMouse || hot ? 1 : 0; onClicked: file.revealed() }
    }

    // ── all, by letter ──
    Item {
        anchors.fill: parent
        visible: opacity > 0; opacity: root.all ? 1 : 0; x: root.all ? 0 : 40
        Behavior on opacity { NumberAnimation { duration: 200 } }
        Behavior on x { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        readonly property var letters: {
            const g = {}
            for (const a of root.all ? root.nakar.apps.all : []) { const l = root.nakar.apps.fold(a.name)[0], k = /[a-z]/.test(l) ? l.toUpperCase() : "#"; (g[k] = g[k] || []).push(a) }
            return Object.keys(g).sort().map(k => ({letter: k, apps: g[k]}))
        }
        id: alphabet
        RoundButton { x: 2; y: 3; size: 34; icon: "back"; label: qsTr("All apps"); onClicked: root.all = false }
        ListView {
            id: list
            anchors { fill: parent; topMargin: 44; rightMargin: 26 }
            clip: true; boundsBehavior: Flickable.StopAtBounds; cacheBuffer: 600
            model: alphabet.letters
            delegate: Item {
                id: group
                required property var modelData
                width: list.width; height: flow.height + 6
                Say { x: 8; y: 13; title: true; size: 20; color: Theme.accentText; text: group.modelData.letter }
                Flow {
                    id: flow
                    x: 40; width: parent.width - 40
                    readonly property int n: Math.max(1, Math.floor(width / 190))
                    Repeater {
                        model: group.modelData.apps
                        Item {
                            id: row
                            required property var modelData
                            width: Math.floor(flow.width / flow.n); height: 50
                            Rectangle { anchors { fill: parent; margins: 2 } radius: 18; color: Theme.fade(Theme.panel, zoneF.containsMouse ? .6 : 0) }
                            Icon { x: 9; anchors.verticalCenter: parent.verticalCenter; size: 32; icon: row.modelData.icon || "application-x-executable" }
                            Say { anchors { left: parent.left; leftMargin: 50; right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } text: row.modelData.name }
                            MouseArea { id: zoneF; anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: Qt.PointingHandCursor; onClicked: e => e.button === Qt.RightButton ? root.menu(row.modelData.id, e, row) : root.launches(row.modelData) }
                        }
                    }
                }
            }
        }
        // the letters, to jump
        Column {
            anchors { right: parent.right; verticalCenter: list.verticalCenter }
            readonly property real tall: Math.min(20, list.height / Math.max(1, alphabet.letters.length))
            id: letterIndex
            Repeater {
                model: alphabet.letters
                Say {
                    required property var modelData
                    required property int index
                    width: 22; height: letterIndex.tall; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    size: 11; strong: 650; text: modelData.letter; color: zoneL.containsMouse ? Theme.accentText : Theme.muted
                    MouseArea { id: zoneL; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: list.positionViewAtIndex(parent.index, ListView.Beginning) }
                }
            }
        }
    }
}
