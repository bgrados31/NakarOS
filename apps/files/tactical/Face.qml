import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."

// Collection face in angular themes: places on top, tabs below, sidebar, path bar with tools, cards,
// right-hand card, the drives on the edge, and bottom search bar.
Item {
    id: face
    required property var app
    readonly property alias page: page
    readonly property alias quick: quick
    readonly property alias side: side
    readonly property Item behind: face
    readonly property bool editing: path.editing
    readonly property point corner: Qt.point(page.x + page.width - 18, bottom.y - 10)
    readonly property real middleX: page.x + page.width / 2
    function toastY(h) { return bottom.y - h - 14; }
    function focusSearch(t) { bottom.input.forceActiveFocus(); if (t) bottom.input.insert(bottom.input.cursorPosition, t); }
    function editPath() { path.edit(); }
    function openSort() { path.tools.openSort(); }

    // the drives go on the right edge when there is room for them
    readonly property bool railed: app.width >= 760 && !app.picker.active

    Streaks { anchors.fill: parent; anchors.topMargin: header.height }
    TopBar { id: header; app: face.app; width: parent.width; rail: face.railed; title: qsTr("Files").toUpperCase(); z: 5 }
    Item {
        id: strip
        visible: !face.app.picker.active
        y: header.height; width: parent.width; height: visible ? 34 : 0; z: 4
        Rectangle { anchors.fill: parent; color: Theme.navA(0.55) }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.08) }
        Tabs {
            anchors.fill: parent; anchors.leftMargin: 12; anchors.rightMargin: 12
            caps: true
            items: face.app.tabItems; current: face.app.cur
            accepts: (urls, i) => face.app.drops.can(urls, i === face.app.cur ? face.app.dir : face.app.tabs[i].dir)
            onPicked: i => face.app.selectTab(i)
            onClosed: i => face.app.closeTab(i)
            onAdded: face.app.newTab(face.app.dir)
            onDropped: (ev, i) => face.app.drops.take(ev, i === face.app.cur ? face.app.dir : face.app.tabs[i].dir)
        }
    }
    PathRow {
        id: path
        app: face.app
        anchors.left: nav.visible && !face.app.drawer ? nav.right : parent.left; anchors.right: side.left; anchors.top: strip.bottom
    }
    Page {
        id: page
        app: face.app
        anchors.left: path.left; anchors.right: side.left; anchors.top: path.bottom; anchors.bottom: bottom.top
    }
    Loader {
        id: side
        active: face.app.width >= 1150 && face.app.prefs.get("details") && !face.app.picker.active
        anchors.right: rail.left; anchors.top: strip.bottom; anchors.bottom: bottom.top
        width: active ? 290 : 0
        sourceComponent: DetailPanel { app: face.app }
    }
    BottomBar { id: bottom; app: face.app; anchors.left: parent.left; anchors.right: rail.left; anchors.bottom: pickBar.top }
    Rail { id: rail; app: face.app; visible: face.railed; anchors.right: parent.right; anchors.top: strip.bottom; anchors.bottom: pickBar.top; width: visible ? 64 : 0 }
    PickBar { id: pickBar; app: face.app; anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom }

    Rectangle { visible: face.app.drawer && face.app.open; anchors.fill: nav.parent; anchors.topMargin: header.height + strip.height; color: Qt.rgba(0, 0, 0, 0.45); MouseArea { anchors.fill: parent; onClicked: face.app.open = false } }
    NavPanel {
        id: nav
        app: face.app
        visible: face.app.navShown
        railed: face.railed
        anchors.left: parent.left; anchors.top: strip.bottom; anchors.bottom: bottom.top
        width: Math.min(face.app.navW, face.app.width - 40)
    }
    LookTactical { id: quick; app: face.app }
}
