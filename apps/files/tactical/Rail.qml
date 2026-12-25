import QtQuick
import Nakar.Parts
import Nakar.Files
import "../Menus.js" as Menus

// The drives, one tile each on the right edge: the one in use, lit; how full it is, below; a stick that is not open yet, an empty slot.
Rectangle {
    id: rail
    required property var app
    readonly property bool atHome: app.dir === app.homeDir || app.dir.startsWith(app.homeDir + "/")
    readonly property var host: app.drives.list.filter(d => d.mounted && (app.homeDir + "/").startsWith(d.path === "/" ? "/" : d.path + "/")).sort((a, b) => b.path.length - a.path.length)[0] ?? null
    readonly property var home: ({ path: app.homeDir, label: app.places.label(app.homeDir), icon: "home", dev: "", mounted: true, eject: false, own: true, free: host?.free ?? 0, total: host?.total ?? 0, used: host?.used ?? 0 })
    color: Theme.mix(Theme.nav, Theme.tileLow, 0.45)
    Rectangle { width: 1; height: parent.height; color: Theme.creamA(0.06) }
    Item {
        id: head
        width: parent.width; height: 58
        VIcon { anchors.centerIn: parent; name: "people"; size: 26; color: Theme.creamA(1); opacity: headMouse.containsMouse ? 1 : 0.75 }
        MouseArea { id: headMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: rail.app.actions.act("newWindow") }
        Tip { side: "left"; shown: headMouse.containsMouse; text: qsTr("New window") + "  ·  Ctrl+N" }
    }
    Column {
        anchors.top: head.bottom; anchors.topMargin: 6; anchors.horizontalCenter: parent.horizontalCenter; spacing: 10
        Repeater {
            // Home first, unless it already is a drive of its own
            model: (rail.app.drives.list.some(d => d.path === rail.app.homeDir) ? [] : [rail.home]).concat(rail.app.drives.list)
            Item {
                id: tile
                required property var modelData
                readonly property var d: modelData
                readonly property bool here: d.own ? rail.atHome : d.mounted && !(rail.atHome && rail.host === d) && rail.app.drives.current?.path === d.path
                readonly property bool hot: mouse.containsMouse || out.containsMouse || spot.containsDrag
                readonly property bool busy: d.dev !== "" && rail.app.drives.busyDev === d.dev
                width: 48; height: 48
                Rectangle {
                    anchors.fill: parent
                    readonly property color base: Theme.mix(Theme.tileLow, Theme.tile, 0.6)
                    color: tile.hot ? Theme.mix(base, Theme.white, 0.1) : tile.d.mounted ? base : "transparent"
                    border.width: tile.here ? 2 : 1; border.color: spot.containsDrag ? Theme.red : tile.here ? Theme.cream : Theme.creamA(tile.d.mounted ? 0.12 : 0.22)
                }
                VIcon {
                    anchors.centerIn: parent; name: tile.d.icon; size: 24
                    property real pulse: 1
                    opacity: (tile.here || tile.hot ? 1 : tile.d.mounted ? 0.75 : 0.4) * pulse
                    SequentialAnimation on pulse {      // it breathes until the drive answers
                        running: tile.busy; loops: Animation.Infinite; alwaysRunToEnd: true
                        NumberAnimation { to: 0.3; duration: 450; easing.type: Easing.InOutSine }
                        NumberAnimation { to: 1; duration: 450; easing.type: Easing.InOutSine }
                    }
                }
                Rectangle { visible: tile.d.mounted; x: 2; anchors.bottom: parent.bottom; anchors.bottomMargin: 2; height: 3; width: (parent.width - 4) * Math.min(1, tile.d.used); color: tile.d.used > 0.9 ? Theme.danger : Theme.creamA(0.6) }
                MouseArea {
                    id: mouse
                    anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: tile.busy ? Qt.BusyCursor : Qt.PointingHandCursor
                    onClicked: ev => {
                        if (ev.button === Qt.LeftButton) return rail.app.actions.act(tile.d.mounted ? "go:" + tile.d.path : "mount:" + tile.d.dev);
                        const p = mapToItem(null, ev.x, ev.y);
                        rail.app.menu.openAt(p.x, p.y, tile.d.own ? rail.app.placeMenu(tile.d.path) : Menus.drive(tile.d));
                    }
                }
                DropSpot { id: spot; anchors.fill: parent; app: rail.app; path: tile.d.path || ""; enabled: tile.d.mounted; opens: !tile.here; onWaited: rail.app.navigate(tile.d.path) }
                Rectangle {
                    visible: tile.d.eject && tile.d.mounted && (tile.hot || tile.busy)
                    anchors.top: parent.top; anchors.right: parent.right; anchors.margins: -5; width: 20; height: 20
                    color: out.containsMouse ? Theme.red : Theme.panel; border.width: 1; border.color: out.containsMouse ? Theme.red : Theme.creamA(0.25)
                    VIcon { anchors.centerIn: parent; name: "eject"; size: 12 }
                    MouseArea { id: out; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: rail.app.actions.act("eject:" + tile.d.dev) }
                }
                Tip { side: "left"; shown: tile.hot; text: tile.d.label + "  ·  " + (out.containsMouse ? qsTr("Eject") : tile.d.mounted ? qsTr("%1 free of %2").arg(Format.human(tile.d.free)).arg(Format.human(tile.d.total)) : qsTr("Click to open")) }
            }
        }
    }
}
