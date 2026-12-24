// Neutral overview (Meta+Tab): virtual desktops (create, remove, rename, drag windows) and type-to-search.
import QtQuick
import QtQuick.Controls.Basic as Controls
import org.kde.kirigami as Kirigami
import Nakar.Parts

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    property string query: ""
    property int selectedIndex: 0
    property string renamingId: ""
    property var dragging: null           // {uuid, row, title, icon, x, y}
    property string dropDesktop: ""       // desktop id or "__new__"

    readonly property var allWindows: nakar.windows.list
    readonly property string curDesktop: nakar.desktops.current
    readonly property var visibleWindows: {
        const q = nakar.apps.fold(query.trim())
        const base = q ? allWindows : allWindows.filter(w => w.allDesktops || !(w.desktops ?? []).length || (w.desktops ?? []).includes(curDesktop))
        if (!q) return base
        return base.filter(w => nakar.apps.fold(w.title + " " + w.app).includes(q))
    }

    onVisibleWindowsChanged: selectedIndex = Math.max(0, Math.min(selectedIndex, visibleWindows.length - 1))
    onVisibleChanged: if (visible) { query = ""; renamingId = ""; selectedIndex = 0; searchField.forceActiveFocus() }
    Component.onCompleted: searchField.forceActiveFocus()

    function desktopNameFor(win) {
        const ds = win.desktops ?? []
        if (win.allDesktops || !ds.length) return ""
        const found = nakar.desktops.list.find(d => d.id === ds[0])
        return found ? found.name : ""
    }

    function activateWin(w) {
        if (!w) return
        const ds = w.desktops ?? []
        if (!w.allDesktops && ds.length && ds[0] !== curDesktop) nakar.desktops.switchTo(ds[0])
        nakar.windows.activateUuid(w.uuid)
        nakar.overviewOpen = false
    }

    function updateDropTarget(gx, gy) {
        let hit = ""
        for (let i = 0; i < deskRepeater.count; i++) {
            const it = deskRepeater.itemAt(i)
            if (!it) continue
            const p = it.mapToItem(root, 0, 0)
            if (gx >= p.x && gx <= p.x + it.width && gy >= p.y && gy <= p.y + it.height) {
                hit = it.modelData.id
                break
            }
        }
        if (!hit) {
            const p = addDeskBtn.mapToItem(root, 0, 0)
            if (gx >= p.x && gx <= p.x + addDeskBtn.width && gy >= p.y && gy <= p.y + addDeskBtn.height) hit = "__new__"
        }
        dropDesktop = hit
    }

    function finishDrag() {
        const d = dragging
        const target = dropDesktop
        dragging = null
        dropDesktop = ""
        if (!d || !target) return
        if (target === "__new__") {
            const uuid = d.uuid
            nakar.desktops.create("", res => {
                if (res && res.ok && res.desktop && res.desktop.id) {
                    nakar.windows.moveUuidToDesktop(uuid, res.desktop.id)
                }
            })
        } else {
            nakar.windows.moveUuidToDesktop(d.uuid, target)
        }
    }

    Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.58) }
    MouseArea { anchors.fill: parent; onClicked: root.nakar.overviewOpen = false }

    // ── top bar of virtual desktops ──
    Item {
        id: topBar
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 20 }
        height: 48
        Row {
            anchors.centerIn: parent
            spacing: 10
            Repeater {
                id: deskRepeater
                model: root.nakar.desktops.list
                Rectangle {
                    id: deskPill
                    required property var modelData
                    readonly property bool isCurrent: modelData.current
                    readonly property bool isDrop: root.dropDesktop === modelData.id
                    readonly property bool isRenaming: root.renamingId === modelData.id
                    width: isRenaming ? 170 : Math.max(120, Math.min(200, nameTxt.implicitWidth + 68))
                    height: 42
                    radius: Math.max(8, root.nakar.theme.radius)
                    color: isDrop ? root.c.accent : isCurrent ? root.c.raised : Qt.alpha(root.c.surface, 0.85)
                    border { width: isDrop || isCurrent ? 2 : 1; color: isDrop || isCurrent ? root.c.accent : root.c.line }

                    Text {
                        id: nameTxt
                        visible: !deskPill.isRenaming
                        anchors { left: parent.left; leftMargin: 12; right: ofDesk.visible ? ofDesk.left : parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                        text: deskPill.modelData.name + " (" + deskPill.modelData.count + ")"
                        textFormat: Text.PlainText; elide: Text.ElideRight
                        color: deskPill.isDrop ? root.c.onAccent : root.c.text
                        font { family: root.nakar.theme.font; pixelSize: 13; weight: deskPill.isCurrent ? Font.DemiBold : Font.Normal }
                    }
                    TextInput {
                        id: renameInput
                        visible: deskPill.isRenaming
                        anchors { left: parent.left; right: parent.right; leftMargin: 10; rightMargin: 10; verticalCenter: parent.verticalCenter }
                        color: root.c.text; clip: true; selectByMouse: true
                        font { family: root.nakar.theme.font; pixelSize: 13 }
                        onVisibleChanged: if (visible) { text = deskPill.modelData.name; selectAll(); forceActiveFocus() }
                        onAccepted: { root.nakar.desktops.rename(deskPill.modelData.id, text); root.renamingId = ""; searchField.forceActiveFocus() }
                        Keys.onEscapePressed: { root.renamingId = ""; searchField.forceActiveFocus() }
                    }
                    MouseArea {
                        anchors.fill: parent
                        enabled: !deskPill.isRenaming
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.nakar.desktops.switchTo(deskPill.modelData.id)
                        onDoubleClicked: root.renamingId = deskPill.modelData.id
                    }
                    Rectangle {
                        id: ofDesk
                        visible: !deskPill.isRenaming && root.nakar.desktops.count > 1
                        anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                        width: 22; height: 22; radius: 11
                        color: ofArea.containsMouse ? "#d94343" : Qt.alpha(root.c.text, 0.12)
                        VIcon { anchors.centerIn: parent; size: 12; name: "close"; color: ofArea.containsMouse ? "#ffffff" : root.c.text }
                        MouseArea { id: ofArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.desktops.remove(deskPill.modelData.id) }
                    }
                }
            }
            Rectangle {
                id: addDeskBtn
                width: 42; height: 42; radius: Math.max(8, root.nakar.theme.radius)
                color: root.dropDesktop === "__new__" ? root.c.accent : Qt.alpha(root.c.surface, addArea.containsMouse ? 0.95 : 0.8)
                border { width: root.dropDesktop === "__new__" ? 2 : 1; color: root.dropDesktop === "__new__" ? root.c.accent : root.c.line }
                VIcon { anchors.centerIn: parent; size: 18; name: "plus"; color: root.dropDesktop === "__new__" ? root.c.onAccent : root.c.text }
                MouseArea { id: addArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.desktops.create("") }
            }
        }
    }

    // ── buscador ──
    Controls.TextField {
        id: searchField
        anchors { horizontalCenter: parent.horizontalCenter; top: topBar.bottom; topMargin: 14 }
        width: Math.min(440, parent.width - 48); height: 40; leftPadding: 14; rightPadding: 14
        text: root.query
        onTextChanged: { root.query = text; root.selectedIndex = 0 }
        placeholderText: qsTr("Type to search windows…")
        color: root.c.text; placeholderTextColor: root.c.muted
        font { family: root.nakar.theme.font; pixelSize: 14 }
        background: Rectangle { radius: Math.max(8, root.nakar.theme.radius); color: root.c.surface; border { width: 1; color: searchField.activeFocus ? root.c.accent : root.c.line } }
        Keys.onPressed: e => {
            const n = root.visibleWindows.length
            if (e.key === Qt.Key_Escape) {
                if (root.query) root.query = ""
                else root.nakar.overviewOpen = false
                e.accepted = true
            } else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && n) {
                root.activateWin(root.visibleWindows[root.selectedIndex])
                e.accepted = true
            } else if (e.key === Qt.Key_Right && n) {
                root.selectedIndex = (root.selectedIndex + 1) % n; e.accepted = true
            } else if (e.key === Qt.Key_Left && n) {
                root.selectedIndex = (root.selectedIndex - 1 + n) % n; e.accepted = true
            } else if (e.key === Qt.Key_Down && n) {
                root.selectedIndex = Math.min(n - 1, root.selectedIndex + grid.cols); e.accepted = true
            } else if (e.key === Qt.Key_Up && n) {
                root.selectedIndex = Math.max(0, root.selectedIndex - grid.cols); e.accepted = true
            }
        }
    }

    // ── window grid ──
    GridView {
        id: grid
        readonly property real maxW: parent.width - 56
        readonly property int maxCols: Math.max(1, Math.min(4, Math.floor(maxW / 290)))
        readonly property int cols: Math.max(1, Math.min(maxCols, root.visibleWindows.length || 1))
        cellWidth: Math.min(360, Math.floor(maxW / cols))
        cellHeight: Math.round(cellWidth * 0.68) + 46
        anchors { horizontalCenter: parent.horizontalCenter; top: searchField.bottom; bottom: parent.bottom; topMargin: 20; bottomMargin: 28 }
        width: Math.min(maxW, cols * cellWidth)
        clip: true
        model: root.visibleWindows

        delegate: Item {
            id: cell
            required property var modelData
            required property int index
            readonly property bool selected: index === root.selectedIndex
            readonly property bool isDragged: root.dragging && root.dragging.uuid === modelData.uuid
            width: grid.cellWidth; height: grid.cellHeight
            opacity: isDragged ? 0.35 : 1

            Rectangle {
                anchors { fill: parent; margins: 10 }
                radius: Math.max(8, root.nakar.theme.radius)
                color: Qt.alpha(root.c.surface, cell.selected || hover.containsMouse ? 0.96 : 0.86)
                border { width: cell.selected || cell.modelData.active ? 2 : 1; color: cell.selected ? root.c.accent : root.c.line }

                Item {
                    anchors { left: parent.left; right: parent.right; top: parent.top; bottom: titleBar.top; margins: 8; bottomMargin: 4 }
                    clip: true
                    Rectangle {
                        anchors.fill: parent; radius: Math.max(4, root.nakar.theme.radius - 2); color: Qt.alpha(root.c.text, 0.08)
                        Kirigami.Icon { anchors.centerIn: parent; width: 48; height: 48; source: cell.modelData.icon; opacity: thumb.has ? 0 : 0.7 }
                        Loader {
                            id: thumb
                            readonly property bool has: status === Loader.Ready && !!item && item.has
                            anchors { fill: parent; margins: 2 }
                            active: root.nakar.overviewOpen
                            source: root.nakar.windows.thumb
                            onLoaded: {
                                item.nakar = root.nakar
                                item.uuid = Qt.binding(() => cell.modelData.uuid)
                                item.active = Qt.binding(() => root.nakar.overviewOpen)
                            }
                        }
                    }
                }

                Item {
                    id: titleBar
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 8 }
                    height: 30
                    Kirigami.Icon { id: ic; width: 18; height: 18; anchors.verticalCenter: parent.verticalCenter; source: cell.modelData.icon }
                    Text {
                        anchors { left: ic.right; leftMargin: 8; right: closeWin.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
                        text: { const d = root.query ? root.desktopNameFor(cell.modelData) : ""; return (cell.modelData.title || cell.modelData.app) + (d ? " · " + d : "") }
                        textFormat: Text.PlainText; elide: Text.ElideRight; color: root.c.text
                        font { family: root.nakar.theme.font; pixelSize: 13; weight: Font.Medium }
                    }
                    Rectangle {
                        id: closeWin
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        width: 24; height: 24; radius: 12
                        visible: hover.containsMouse || cell.selected
                        color: closeWinArea.containsMouse ? "#d94343" : Qt.alpha(root.c.text, 0.12)
                        VIcon { anchors.centerIn: parent; size: 13; name: "close"; color: closeWinArea.containsMouse ? "#ffffff" : root.c.text }
                        MouseArea { id: closeWinArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.windows.closeUuid(cell.modelData.uuid) }
                    }
                }

                MouseArea {
                    id: hover
                    anchors { fill: parent; bottomMargin: 34 }
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                    cursorShape: Qt.PointingHandCursor
                    property real pressX: 0
                    property real pressY: 0
                    property bool moved: false
                    onEntered: root.selectedIndex = cell.index
                    onPressed: e => { pressX = e.x; pressY = e.y; moved = false }
                    onPositionChanged: e => {
                        if (!(pressedButtons & Qt.LeftButton)) return
                        if (!moved && Math.hypot(e.x - pressX, e.y - pressY) < 10) return
                        moved = true
                        const p = mapToItem(root, e.x, e.y)
                        root.dragging = { uuid: cell.modelData.uuid, row: cell.modelData.row, title: cell.modelData.title, icon: cell.modelData.icon, x: p.x, y: p.y }
                        root.updateDropTarget(p.x, p.y)
                    }
                    onReleased: {
                        if (moved) { root.finishDrag(); moved = false }
                    }
                    onClicked: e => {
                        if (moved) return
                        if (e.button === Qt.MiddleButton) root.nakar.windows.closeUuid(cell.modelData.uuid)
                        else root.activateWin(cell.modelData)
                    }
                }
            }
        }
    }

    Text {
        visible: root.visibleWindows.length === 0
        anchors.centerIn: grid
        text: root.query ? qsTr("No windows match \"%1\"").arg(root.query) : qsTr("No windows on this desktop")
        textFormat: Text.PlainText
        color: "#e6ffffff"
        font { family: root.nakar.theme.font; pixelSize: 16 }
    }

    // ── drag ghost for a window ──
    Rectangle {
        visible: root.dragging !== null
        x: (root.dragging?.x ?? 0) - width / 2
        y: (root.dragging?.y ?? 0) - height / 2
        width: 210; height: 42; radius: Math.max(8, root.nakar.theme.radius)
        color: root.c.raised; border { width: 2; color: root.c.accent }
        Row {
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 } spacing: 8
            Kirigami.Icon { width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter; source: root.dragging?.icon }
            Text {
                width: parent.width - 28; anchors.verticalCenter: parent.verticalCenter
                text: root.dragging?.title ?? ""; textFormat: Text.PlainText; elide: Text.ElideRight
                color: root.c.text; font { family: root.nakar.theme.font; pixelSize: 13; weight: Font.DemiBold }
            }
        }
    }
}
