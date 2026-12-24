import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Start page: your places, favorites, and drives, each shown as a glass filled to its usage.
// Below are recently opened items, which are actual files.
// Everything aligns to the same columns as the files below: a place spans one; a drive spans two.
Column {
    id: start
    required property var app
    required property var sets               // the Columns of the file view
    width: parent ? parent.width : 0
    readonly property int unit: sets.w >= 132 ? 1 : Math.min(sets.n, 2)
    readonly property int pair: Math.min(sets.n, Math.ceil(272 / (sets.w + Theme.gutter)))
    // Drives in more than one row share out the whole width: a leftover column would look like a missing one
    readonly property int abreast: Math.max(1, Math.floor(sets.n / pair))
    readonly property bool rows: app.drives.list.length > abreast
    readonly property real share: rows ? (sets.cellX(sets.n - 1, 1) + sets.wide(1) - sets.cellX(0, 1) - (abreast - 1) * Theme.gutter) / abreast : sets.wide(pair)
    component Gap: Item { width: 1; height: 24 }

    SectionHead { width: parent.width; text: qsTr("Your places") }
    Item {
        width: parent.width; height: childrenRect.height
        Repeater {
            model: start.app.places.list.slice(1).concat(start.app.places.favorites.map(f => ({ label: f.label, path: f.path, icon: "", fav: true })))
            Item {
                id: tile
                required property var modelData
                required property int index
                x: start.sets.cellX(index, start.unit); y: start.sets.cellY(index, height, start.unit)
                width: start.sets.wide(start.unit); height: 72
                Slab { anchors.fill: parent; hot: mouse.containsMouse; drop: spot.containsDrag }
                EntryIcon { id: art; x: tile.width < 150 ? 10 : 12; anchors.verticalCenter: parent.verticalCenter; size: tile.width < 150 ? 36 : 48; app: start.app; open: spot.containsDrag || mouse.containsMouse; entry: ({ name: tile.modelData.label, path: tile.modelData.path, isDir: true, cat: "dir", suffix: "", size: 0, mtime: 0, broken: false }) }
                Say { anchors.left: art.right; anchors.leftMargin: tile.width < 150 ? 8 : 10; anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; text: tile.modelData.label; strong: 620; size: tile.width < 170 ? 13 : 14 }
                MouseArea {
                    id: mouse
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                    onClicked: ev => {
                        if (ev.button === Qt.MiddleButton) return start.app.newTab(tile.modelData.path);
                        if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); return start.app.menu.openAt(p.x, p.y, start.app.placeMenu(tile.modelData.path)); }
                        start.app.navigate(tile.modelData.path);
                    }
                }
                DropSpot { id: spot; anchors.fill: parent; app: start.app; path: tile.modelData.path; onWaited: start.app.navigate(path) }
            }
        }
    }
    Gap { visible: start.app.drives.list.length > 0 }
    SectionHead { visible: start.app.drives.list.length > 0; width: parent.width; text: qsTr("Drives") }
    Item {
        width: parent.width; height: childrenRect.height
        Repeater {
            model: start.app.drives.list
            Item {
                id: disk
                required property var modelData
                required property int index
                x: start.sets.cellX(0, 1) + index % start.abreast * (start.share + Theme.gutter); y: start.sets.cellY(index, height, start.pair)
                readonly property bool full: modelData.used > 0.9
                readonly property bool busy: modelData.dev !== "" && start.app.drives.busyDev === modelData.dev
                width: start.share; height: 92
                Slab { anchors.fill: parent; hot: drv.containsMouse; drop: over.containsDrag }
                // water level matches usage
                Item {
                    x: 12; width: 48; height: 68; anchors.verticalCenter: parent.verticalCenter
                    Rectangle { anchors.fill: parent; radius: 16; color: Theme.creamA(0.07) }
                    Rectangle {
                        visible: disk.modelData.mounted
                        anchors.bottom: parent.bottom; width: parent.width; radius: Math.min(16, height / 2); height: Math.max(12, parent.height * disk.modelData.used)
                        gradient: Gradient { GradientStop { position: 0; color: disk.full ? Theme.fade(Theme.danger, 0.75) : "#8fdcd4" } GradientStop { position: 1; color: disk.full ? Theme.danger : "#3fa9ad" } }
                    }
                    VIcon { anchors.centerIn: parent; name: disk.modelData.icon; size: 24; color: disk.modelData.used > 0.55 ? "#ffffff" : Theme.cream }
                }
                Column {
                    x: 72; width: parent.width - x - (out.visible ? 52 : 16); anchors.verticalCenter: parent.verticalCenter; spacing: 3
                    Say { width: parent.width; text: disk.modelData.label; strong: 640; size: 15 }
                    Say { width: parent.width; quiet: true; size: 13; color: disk.full ? Theme.danger : Theme.muted
                          text: disk.busy ? qsTr("One moment…") : !disk.modelData.mounted ? qsTr("Click to open") : qsTr("%1 free of %2").arg(Format.human(disk.modelData.free), Format.human(disk.modelData.total)) }
                }
                MouseArea {
                    id: drv
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: ev => {
                        if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); return start.app.menu.openAt(p.x, p.y, Menus.drive(disk.modelData)); }
                        if (disk.modelData.mounted) start.app.navigate(disk.modelData.path); else start.app.drives.mount(disk.modelData.dev);
                    }
                }
                DropSpot { id: over; anchors.fill: parent; app: start.app; path: disk.modelData.path; enabled: disk.modelData.mounted; onWaited: start.app.navigate(path) }
                RoundButton { id: out; visible: disk.modelData.eject && disk.modelData.mounted; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; icon: "eject"; tip: qsTr("Eject"); onClicked: start.app.actions.act("eject:" + disk.modelData.dev) }
            }
        }
    }
    Gap {}
}
