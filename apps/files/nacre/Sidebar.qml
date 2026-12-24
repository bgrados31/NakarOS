import QtQuick
import Nakar.Parts
import Nakar.Files
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// Left panel (F9), a full-height island: home, places, favorites, and drives; trash at the bottom.
// A drop marks the current location. Anything dropped onto a row goes inside.
Item {
    id: side
    objectName: "panel"
    required property var app
    property Item behind: null
    readonly property var places: app.places
    readonly property int rowH: 38
    readonly property var rows: {
        const go = (path, label, icon) => ({ path: path, label: label, icon: icon }), out = [go(places.start, qsTr("Home"), "home"), go(places.recent, qsTr("Recent"), "clock"), go(places.starred, qsTr("Starred"), "starLine")];
        out.push({ title: qsTr("Places") });
        places.list.forEach(p => out.push(go(p.path, p.label, p.icon)));
        if (places.favorites.length) { out.push({ title: qsTr("Bookmarks") }); places.favorites.forEach(f => out.push(go(f.path, f.label, "folder"))); }
        if (app.drives.list.length) { out.push({ title: qsTr("Drives") }); app.drives.list.forEach(d => out.push({ path: d.mounted ? d.path : "", label: d.label, icon: d.icon, drive: d })); }
        let y = 0;
        out.forEach(r => { r.y = y; r.h = r.title ? 34 : r.drive && r.drive.mounted ? 46 : rowH; y += r.h; });
        return out;
    }
    readonly property var here: rows.find(r => r.path && r.path === app.dir) || null
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onWheel: w => w.accepted = true }
    Glass { anchors.fill: parent; behind: side.behind; radius: 26 }

    component Line: Item {
        id: line
        property var r: ({})
        readonly property bool on: !!r.path && r.path === side.app.dir
        readonly property var d: r.drive || null
        MouseArea {
            id: mouse
            anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            onClicked: ev => {
                if (ev.button === Qt.RightButton) { const p = mapToItem(null, ev.x, ev.y); return side.app.menu.openAt(p.x, p.y, line.d ? Menus.drive(line.d) : side.app.placeMenu(line.r.path)); }
                if (!line.r.path) return side.app.drives.mount(line.d.dev);
                if (ev.button === Qt.MiddleButton) side.app.newTab(line.r.path); else side.app.navigate(line.r.path);
            }
        }
        DropSpot { id: spot; anchors.fill: parent; app: side.app; path: line.r.path || ""; enabled: path !== ""; opens: !side.app.isVirtual(path) && !line.on; onWaited: side.app.navigate(path) }
        Rectangle { anchors.fill: parent; radius: 16; color: spot.containsDrag ? Theme.fade(Theme.red, 0.3) : Theme.creamA(mouse.containsMouse && !line.on ? 0.06 : 0) }
        VIcon { id: sign; x: 12; y: (side.rowH - height) / 2; name: line.r.icon || "folder"; size: 19; color: line.on ? Theme.accentText : Theme.cream; opacity: line.d && !line.d.mounted ? 0.5 : 1 }
        Say { x: 42; y: (side.rowH - height) / 2; width: parent.width - x - (out.visible ? 38 : 10); text: line.r.label || ""; strong: line.on ? 660 : 530; color: line.on ? Theme.accentText : Theme.cream; opacity: line.d && !line.d.mounted ? 0.6 : 1 }
        Rectangle {
            visible: !!line.d && line.d.mounted
            x: 42; y: 33; width: parent.width - x - 14; height: 4; radius: 2; color: Theme.creamA(0.1)
            Rectangle { width: Math.max(4, parent.width * (line.d ? line.d.used : 0)); height: 4; radius: 2; color: line.d && line.d.used > 0.9 ? Theme.danger : "#4cb8b6" }
        }
        RoundButton { id: out; visible: !!line.d && line.d.eject && line.d.mounted; anchors.right: parent.right; anchors.rightMargin: 4; y: 3; size: 30; icon: "eject"; tip: qsTr("Eject"); onClicked: side.app.actions.act("eject:" + line.d.dev) }
    }
    Flickable {
        id: flick
        anchors.fill: parent; anchors.margins: 8; anchors.bottomMargin: foot.height + 12
        contentHeight: side.rows.length ? side.rows[side.rows.length - 1].y + side.rows[side.rows.length - 1].h : 0
        clip: true; boundsBehavior: Flickable.StopAtBounds
        Drop { width: flick.width; height: flick.contentHeight; vertical: true; radius: 16; from: side.here ? side.here.y : 0; to: side.here ? side.here.y + side.here.h : 0 }
        Repeater {
            model: side.rows
            Item {
                id: slot
                required property var modelData
                y: modelData.y; width: flick.width; height: modelData.h
                Say { visible: !!slot.modelData.title; x: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 6; text: slot.modelData.title || ""; quiet: true; size: 12; strong: 640 }
                Line { visible: !slot.modelData.title; anchors.fill: parent; r: slot.modelData }
            }
        }
    }
    Column {
        id: foot
        anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 8
        Item { width: parent.width; height: 9; Rectangle { y: 2; x: 10; width: parent.width - 20; height: 1; color: Theme.creamA(0.09) } }
        Item {
            width: parent.width; height: side.rowH
            Drop { anchors.fill: parent; vertical: true; radius: 16; from: 0; to: side.app.inTrash ? height : 0 }
            Line { anchors.fill: parent; r: ({ path: side.app.trashDir, label: qsTr("Trash"), icon: "trash" }) }
        }
    }
}
