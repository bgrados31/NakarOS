import QtQuick

// Menu: context menu and dropdown menus. `entries` are { label, act, key, danger, icon, on } or { sep: true };
// choosing one emits `picked(act)`. With the keyboard: step(±1), activate(), and close(). Shrinks to fit, then scrolls.
Item {
    id: menu
    property var entries: []
    property Item behind: null            // what is blurred underneath; the menu cannot be inside it
    property int cur: -1
    property real lastX: 0                // where it opened, to open another in its place
    property real lastY: 0
    signal picked(string act)
    anchors.fill: parent
    visible: false
    z: 850

    readonly property real fullH: entries.reduce((h, e) => h + (e.sep ? 9 : fullRow), 0) + 12
    readonly property int fullRow: Theme.angular ? 32 : 36
    readonly property bool tight: fullH > height - 8
    readonly property int rowH: tight ? 26 : fullRow
    readonly property int sepH: tight ? 5 : 9
    readonly property bool icons: entries.some(e => e.icon || e.on !== undefined)

    function openAt(x, y, list) { lastX = x; lastY = y; entries = list; cur = -1; flick.contentY = 0; visible = list.length > 0; }
    // below a button (or above if it does not fit), aligned to its right edge with `right`
    function openFrom(item, list, right) {
        const p = item.mapToItem(menu, right ? item.width - panel.width : 0, item.height + 4);
        const h = list.reduce((n, e) => n + (e.sep ? 9 : fullRow), 0) + 12;
        openAt(p.x, p.y + h > height && p.y > height / 2 ? p.y - item.height - 8 - h : p.y, list);
    }
    function close() { visible = false; }
    function step(d) {
        let i = cur < 0 && d < 0 ? 0 : cur;
        for (let n = 0; n < entries.length; n++) {
            i = (i + d + entries.length) % entries.length;
            if (!entries[i].sep && entries[i].act) { cur = i; return; }
        }
    }
    function choose(i) { const act = entries[i] ? entries[i].act : ""; if (!act) return; close(); picked(act); }
    function activate() { if (cur >= 0) choose(cur); }
    onCurChanged: {
        if (cur < 0) return;
        let top = 0;
        for (let i = 0; i < cur; i++) top += entries[i].sep ? sepH : rowH;
        if (top < flick.contentY) flick.contentY = top;
        else if (top + rowH > flick.contentY + flick.height) flick.contentY = top + rowH - flick.height;
    }

    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onPressed: menu.close(); onWheel: menu.close() }
    Item {
        id: panel
        width: Math.min(264, menu.width - 8)
        height: Math.min(col.implicitHeight + 12, menu.height - 8)
        x: Math.round(Math.max(4, Math.min(menu.lastX, menu.width - width - 4)))
        y: Math.round(Math.max(4, Math.min(menu.lastY, menu.height - height - 4)))
        Frost { anchors.fill: parent; behind: menu.behind; at: Qt.point(panel.x, panel.y) }
        Rectangle { visible: Theme.angular; width: parent.width; height: 2; color: Theme.red }
        Flickable {
            id: flick
            anchors.fill: parent; anchors.topMargin: 6; anchors.bottomMargin: 6
            contentHeight: col.implicitHeight; interactive: contentHeight > height
            boundsBehavior: Flickable.StopAtBounds; clip: true
            Column {
                id: col
                width: flick.width
                Repeater {
                    model: menu.entries
                    Item {
                        id: row
                        required property var modelData
                        required property int index
                        readonly property bool sep: !!modelData.sep
                        readonly property bool live: !sep && !!modelData.act
                        width: col.width; height: sep ? menu.sepH : menu.rowH
                        Rectangle { visible: row.sep; anchors.centerIn: parent; width: parent.width - 24; height: 1; color: Theme.creamA(0.1) }
                        Rectangle {
                            visible: row.live && (mouse.containsMouse || menu.cur === row.index)
                            anchors.fill: parent; anchors.margins: Theme.angular ? 0 : 2; anchors.leftMargin: Theme.angular ? 0 : 5; anchors.rightMargin: anchors.leftMargin
                            radius: Theme.angular ? 0 : 12; color: row.modelData.danger ? Theme.fade(Theme.danger, 0.18) : Theme.angular ? Theme.fade(Theme.red, 0.18) : Theme.creamA(0.08)
                            Rectangle { visible: Theme.angular; width: 2; height: parent.height; color: Theme.red }
                        }
                        VIcon {
                            visible: !row.sep && (row.modelData.on === true || !!row.modelData.icon)
                            x: 13; anchors.verticalCenter: parent.verticalCenter
                            name: row.modelData.on === true ? "check" : row.modelData.icon || "check"; size: Theme.angular ? 14 : 18; color: row.modelData.on ? Theme.red : label.color
                        }
                        Text {
                            id: label
                            visible: !row.sep
                            anchors.left: parent.left; anchors.leftMargin: menu.icons ? (Theme.angular ? 37 : 42) : 16; anchors.right: shortcut.left; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter
                            elide: Text.ElideRight
                            text: Theme.phrase(row.modelData.label || "")
                            color: row.modelData.danger ? Qt.lighter(Theme.danger, 1.1) : row.live ? Theme.cream : Theme.muted
                            font.family: Theme.cond; font.pixelSize: menu.tight || !Theme.angular ? 14 : 15; font.weight: Theme.angular ? Font.DemiBold : 540; font.letterSpacing: Theme.angular ? 0.8 : 0
                        }
                        Text {
                            id: shortcut
                            anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter
                            width: text === "" ? 0 : implicitWidth
                            text: row.modelData.key || ""; color: Theme.muted; font.family: Theme.cond; font.pixelSize: 12
                        }
                        MouseArea { id: mouse; anchors.fill: parent; enabled: row.live; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: menu.choose(row.index) }
                    }
                }
            }
        }
        // there is more above or below
        Text { visible: flick.contentY > 1; anchors.horizontalCenter: parent.horizontalCenter; y: 1; text: "▴"; color: Theme.cream; font.pixelSize: 12 }
        Text { visible: flick.contentY < flick.contentHeight - flick.height - 1; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; text: "▾"; color: Theme.cream; font.pixelSize: 12 }
    }
}
