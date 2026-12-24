// Tide overview (Meta+Tab): all windows with live thumbnails, virtual desktops (drag, create, remove, rename), and type-to-search.
import QtQuick
import Quickshell
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    property string query: ""
    property int marked: 0
    property string renaming: ""
    property var carried: null            // {uuid, row, title, icon, x, y}
    property string overDesktop: ""   // desktop id or "__fresh__"
    Kirigami.Theme.inherit: false; Kirigami.Theme.textColor: c.text

    readonly property var all: nakar.windows.list
    readonly property string current: nakar.desktops.current
    readonly property var visibles: {
        const q = nakar.apps.fold(query.trim())
        const base = q ? all : all.filter(w => w.allDesktops || !(w.desktops ?? []).length || (w.desktops ?? []).includes(current))
        if (!q) return base
        return base.filter(w => nakar.apps.fold(w.title + " " + w.app).includes(q))
    }

    onVisiblesChanged: marked = Math.max(0, Math.min(marked, visibles.length - 1))
    onVisibleChanged: if (visible) prepares()
    Component.onCompleted: prepares()

    function prepares() {
        query = ""
        field.text = ""
        renaming = ""
        marked = 0
        field.forceActiveFocus()
    }

    function desktopOf(w) {
        const ds = w.desktops ?? []
        if (w.allDesktops || !ds.length) return ""
        const d = nakar.desktops.list.find(x => x.id === ds[0])
        return d ? d.name : ""
    }

    function opens(w) {
        if (!w) return
        const ds = w.desktops ?? []
        if (!w.allDesktops && ds.length && ds[0] !== current) nakar.desktops.switchTo(ds[0])
        nakar.windows.activateUuid(w.uuid)
        nakar.overviewOpen = false
    }

    function findDestination(gx, gy) {
        let hit = ""
        for (let i = 0; i < repDesktops.count; i++) {
            const it = repDesktops.itemAt(i)
            if (!it) continue
            const p = it.mapToItem(root, 0, 0)
            if (gx >= p.x && gx <= p.x + it.width && gy >= p.y && gy <= p.y + it.height) {
                hit = it.modelData.id
                break
            }
        }
        if (!hit) {
            const p = freshButton.mapToItem(root, 0, 0)
            if (gx >= p.x && gx <= p.x + freshButton.width && gy >= p.y && gy <= p.y + freshButton.height) hit = "__fresh__"
        }
        overDesktop = hit
    }

    function loose() {
        const d = carried
        const dest = overDesktop
        carried = null
        overDesktop = ""
        if (!d || !dest) return
        if (dest === "__fresh__") {
            const uuid = d.uuid
            nakar.desktops.create("", res => {
                if (res && res.ok && res.desktop && res.desktop.id) {
                    nakar.windows.moveUuidToDesktop(uuid, res.desktop.id)
                }
            })
        } else {
            nakar.windows.moveUuidToDesktop(d.uuid, dest)
        }
    }

    // Opaque background with the desktop wallpaper (no real windows peeking through behind)
    Rectangle { anchors.fill: parent; color: root.nakar.mode.dark ? "#050709" : "#0b1a20" }
    Image {
        anchors.fill: parent
        source: root.nakar.wallpaper.still || root.nakar.wallpaper.file || ""
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
    }
    Rectangle { anchors.fill: parent; color: Qt.alpha("#000000", root.nakar.mode.dark ? 0.56 : 0.36) }
    MouseArea { anchors.fill: parent; onClicked: root.nakar.overviewOpen = false }

    Crystal {
        anchors.fill: parent
        nakar: root.nakar
        screen: root.QsWindow.window?.screen
        drops: [desktopsBar, searchBox]
        tint: Qt.alpha(root.c.surface, root.nakar.wallpaper.fog(.72))
        melt: 28; bevel: 16
    }

    // ── top strip of virtual desktops ──
    Droplet {
        id: desktopsBar
        nakar: root.nakar
        anchors.horizontalCenter: parent.horizontalCenter
        y: 18
        width: Math.min(parent.width - 36, Math.max(220, desktopsRow.implicitWidth + 24))
        height: 56
        radius: 28
        MouseArea { anchors.fill: parent }

        Row {
            id: desktopsRow
            anchors.centerIn: parent
            spacing: 8

            Repeater {
                id: repDesktops
                model: root.nakar.desktops.list
                Item {
                    id: entryE
                    required property var modelData
                    readonly property bool currentE: modelData.current
                    readonly property bool destination: root.overDesktop === modelData.id
                    readonly property bool editing: root.renaming === modelData.id
                    readonly property bool showsButtons: !editing && (zoneE.containsMouse || renBtn.hot || removeE.hot)
                    width: editing ? 180 : Math.max(118, Math.min(230, nameE.implicitWidth + (showsButtons ? (removeE.visible ? 78 : 50) : 28)))
                    Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 130; easing.type: Easing.OutCubic } }
                    height: 40

                    Rectangle {
                        anchors.fill: parent
                        radius: 20
                        color: entryE.destination ? Theme.red : entryE.currentE ? Theme.fade(Theme.panel, .92) : Theme.fade(Theme.panel, zoneE.containsMouse ? .62 : .30)
                        border { width: entryE.destination || entryE.currentE ? 2 : 1; color: entryE.destination || entryE.currentE ? Theme.red : Theme.lineA(.14) }
                        Behavior on color { ColorAnimation { duration: 110 } }
                    }

                    Row {
                        id: nameE
                        visible: !entryE.editing
                        x: 14; anchors.verticalCenter: parent.verticalCenter; spacing: 7
                        Say {
                            text: entryE.modelData.name
                            size: 13; strong: entryE.currentE ? 660 : 540
                            color: entryE.destination ? Theme.redText : Theme.cream
                            width: Math.min(implicitWidth, 128)
                        }
                        Rectangle {
                            width: Math.max(20, countE.implicitWidth + 10); height: 20; radius: 10
                            anchors.verticalCenter: parent.verticalCenter
                            color: entryE.destination ? Qt.alpha(Theme.redText, .22) : Theme.creamA(.12)
                            Say { id: countE; anchors.centerIn: parent; size: 11; strong: 640; text: String(entryE.modelData.count); color: entryE.destination ? Theme.redText : Theme.muted }
                        }
                    }

                    TextInput {
                        visible: entryE.editing
                        anchors { left: parent.left; right: parent.right; leftMargin: 12; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText; clip: true; selectByMouse: true
                        font { family: Theme.ui; pixelSize: 13; weight: 560 }
                        onVisibleChanged: if (visible) { text = entryE.modelData.name; selectAll(); forceActiveFocus() }
                        onAccepted: { root.nakar.desktops.rename(entryE.modelData.id, text); root.renaming = ""; field.forceActiveFocus() }
                        Keys.onEscapePressed: { root.renaming = ""; field.forceActiveFocus() }
                    }

                    MouseArea {
                        id: zoneE
                        anchors.fill: parent
                        enabled: !entryE.editing
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.nakar.desktops.switchTo(entryE.modelData.id)
                        onDoubleClicked: root.renaming = entryE.modelData.id
                    }

                    Row {
                        visible: entryE.showsButtons
                        anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                        spacing: 2
                        RoundButton {
                            id: renBtn
                            size: 26; icon: "rename"; tip: qsTr("Rename")
                            onClicked: root.renaming = entryE.modelData.id
                        }
                        RoundButton {
                            id: removeE
                            visible: root.nakar.desktops.count > 1
                            size: 26; icon: "close"; danger: true; tip: qsTr("Remove desktop")
                            onClicked: root.nakar.desktops.remove(entryE.modelData.id)
                        }
                    }
                }
            }

            // + New desktop button (also accepts dropped windows)
            Item {
                id: freshButton
                width: 40; height: 40
                Rectangle {
                    anchors.fill: parent; radius: 20
                    color: root.overDesktop === "__fresh__" ? Theme.red : Theme.fade(Theme.panel, zoneN.containsMouse ? .76 : .38)
                    border { width: root.overDesktop === "__fresh__" ? 2 : 1; color: root.overDesktop === "__fresh__" ? Theme.red : Theme.lineA(.14) }
                }
                VIcon { anchors.centerIn: parent; size: 18; name: "plus"; color: root.overDesktop === "__fresh__" ? Theme.redText : Theme.cream }
                MouseArea { id: zoneN; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.nakar.desktops.create("") }
                Tip { shown: zoneN.containsMouse; side: "below"; text: qsTr("New desktop") }
            }
        }
    }

    // ── search pill ──
    Droplet {
        id: searchBox
        nakar: root.nakar
        anchors.horizontalCenter: parent.horizontalCenter
        y: desktopsBar.y + desktopsBar.height + 14
        width: Math.min(480, parent.width - 40)
        height: 48
        radius: 24
        MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onClicked: field.forceActiveFocus() }
        VIcon { x: 16; anchors.verticalCenter: parent.verticalCenter; size: 20; name: "search" }
        TextInput {
            id: field
            anchors { left: parent.left; leftMargin: 46; right: cleanB.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
            focus: true; clip: true; selectByMouse: true
            color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font { family: Theme.ui; pixelSize: 16; weight: 540 }
            onTextChanged: { root.query = text; root.marked = 0 }
            Keys.onPressed: e => {
                const n = root.visibles.length
                if (e.key === Qt.Key_Escape) {
                    if (field.text) field.text = ""
                    else root.nakar.overviewOpen = false
                    e.accepted = true
                } else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && n) {
                    root.opens(root.visibles[root.marked])
                    e.accepted = true
                } else if (e.key === Qt.Key_Right && n) {
                    root.marked = (root.marked + 1) % n; e.accepted = true
                } else if (e.key === Qt.Key_Left && n) {
                    root.marked = (root.marked - 1 + n) % n; e.accepted = true
                } else if (e.key === Qt.Key_Down && n) {
                    root.marked = Math.min(n - 1, root.marked + grid.cols); e.accepted = true
                } else if (e.key === Qt.Key_Up && n) {
                    root.marked = Math.max(0, root.marked - grid.cols); e.accepted = true
                } else if (e.key === Qt.Key_Delete && !field.text && n) {
                    root.nakar.windows.closeUuid(root.visibles[root.marked].uuid); e.accepted = true
                }
            }
            Say { visible: !field.text && !field.preeditText; anchors.fill: parent; verticalAlignment: Text.AlignVCenter; quiet: true; size: 15; text: qsTr("Search windows") }
        }
        RoundButton { id: cleanB; visible: field.text !== ""; anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } size: 32; icon: "close"; tip: qsTr("Clear", "search"); onClicked: { field.text = ""; field.forceActiveFocus() } }
    }

    // ── live window grid ──
    GridView {
        id: grid
        readonly property real maxWide: parent.width - 56
        readonly property int maxCols: Math.max(1, Math.min(4, Math.floor(maxWide / 300)))
        readonly property int cols: Math.max(1, Math.min(maxCols, root.visibles.length || 1))
        cellWidth: Math.min(380, Math.floor(maxWide / cols))
        cellHeight: Math.round(cellWidth * 0.66) + 52
        anchors { horizontalCenter: parent.horizontalCenter; top: searchBox.bottom; bottom: parent.bottom; topMargin: 18; bottomMargin: 28 }
        width: Math.min(maxWide, cols * cellWidth)
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: root.visibles

        delegate: Item {
            id: card
            required property var modelData
            required property int index
            readonly property bool chosen: index === root.marked
            readonly property bool dragged: root.carried !== null && root.carried.uuid === modelData.uuid
            width: grid.cellWidth; height: grid.cellHeight
            opacity: dragged ? 0.35 : 1

            Rectangle {
                anchors { fill: parent; margins: 10 }
                radius: 24
                color: Qt.alpha(root.c.surface, card.chosen || zoneT.containsMouse ? .92 : .78)
                border { width: card.chosen || card.modelData.active ? 2.5 : 1; color: card.chosen ? Theme.red : Theme.lineA(.18) }
                Behavior on color { ColorAnimation { duration: 110 } }

                Rectangle {
                    anchors { left: parent.left; right: parent.right; top: parent.top; bottom: footT.top; margins: 10; bottomMargin: 6 }
                    radius: 16; clip: true; color: Theme.creamA(.08)
                    Kirigami.Icon { anchors.centerIn: parent; width: 48; height: 48; source: card.modelData.icon; opacity: thumbnail.has ? 0 : .78 }
                    Loader {
                        id: thumbnail
                        readonly property bool has: status === Loader.Ready && !!item && item.has
                        anchors { fill: parent; margins: 2 }
                        active: root.nakar.overviewOpen
                        source: root.nakar.windows.thumb
                        onLoaded: {
                            item.nakar = root.nakar
                            item.uuid = Qt.binding(() => card.modelData.uuid)
                            item.active = Qt.binding(() => root.nakar.overviewOpen)
                        }
                    }
                    // Desktop label when searching across all
                    Rectangle {
                        visible: root.query.trim() !== "" && root.desktopOf(card.modelData) !== ""
                        anchors { left: parent.left; top: parent.top; margins: 8 }
                        width: etiqE.implicitWidth + 16; height: 24; radius: 12
                        color: Qt.alpha(root.c.surface, .88)
                        Say { id: etiqE; anchors.centerIn: parent; size: 11; strong: 640; text: root.desktopOf(card.modelData) }
                    }
                }

                Item {
                    id: footT
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 14; rightMargin: 10; bottomMargin: 8 }
                    height: 34
                    Kirigami.Icon { id: icoT; width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter; source: card.modelData.icon }
                    Say {
                        anchors { left: icoT.right; leftMargin: 9; right: closeT.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
                        text: card.modelData.title || card.modelData.app
                        size: 13; strong: card.chosen ? 660 : 560
                    }
                    RoundButton {
                        id: closeT
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        size: 30; icon: "close"; danger: true; tip: qsTr("Close")
                        opacity: zoneT.containsMouse || card.chosen || hot ? 1 : 0
                        onClicked: root.nakar.windows.closeUuid(card.modelData.uuid)
                    }
                }

                MouseArea {
                    id: zoneT
                    anchors { fill: parent; bottomMargin: 42 }
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                    cursorShape: Qt.PointingHandCursor
                    property real px: 0
                    property real py: 0
                    property bool moved: false
                    onEntered: root.marked = card.index
                    onPressed: e => { px = e.x; py = e.y; moved = false }
                    onPositionChanged: e => {
                        if (!(pressedButtons & Qt.LeftButton)) return
                        if (!moved && Math.hypot(e.x - px, e.y - py) < 10) return
                        moved = true
                        const p = mapToItem(root, e.x, e.y)
                        root.carried = { uuid: card.modelData.uuid, row: card.modelData.row, title: card.modelData.title, icon: card.modelData.icon, x: p.x, y: p.y }
                        root.findDestination(p.x, p.y)
                    }
                    onReleased: { if (moved) { root.loose(); moved = false } }
                    onClicked: e => {
                        if (moved) return
                        if (e.button === Qt.MiddleButton) root.nakar.windows.closeUuid(card.modelData.uuid)
                        else root.opens(card.modelData)
                    }
                }
            }
        }
    }

    Column {
        visible: root.visibles.length === 0
        anchors.centerIn: grid; spacing: 8
        VIcon { anchors.horizontalCenter: parent.horizontalCenter; size: 40; name: "grid"; color: "#ccffffff" }
        Say {
            anchors.horizontalCenter: parent.horizontalCenter
            size: 16; color: "#f0ffffff"
            text: root.query ? qsTr("No windows match \"%1\"").arg(root.query) : qsTr("No windows on this desktop")
        }
    }

    // ── floating card when dragging a window to another desktop ──
    Rectangle {
        visible: root.carried !== null
        x: (root.carried?.x ?? 0) - width / 2
        y: (root.carried?.y ?? 0) - height / 2
        width: 230; height: 46; radius: 23
        color: root.c.raised
        border { width: 2; color: Theme.red }
        Row {
            anchors { fill: parent; leftMargin: 12; rightMargin: 12 } spacing: 9
            Kirigami.Icon { width: 22; height: 22; anchors.verticalCenter: parent.verticalCenter; source: root.carried?.icon }
            Say { width: parent.width - 31; anchors.verticalCenter: parent.verticalCenter; size: 13; strong: 640; text: root.carried?.title ?? "" }
        }
    }
}
