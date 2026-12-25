import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Index
import "../Menus.js" as Menus

// The bar of Settings: the plate, where you are, the search in sight and the window buttons. When it narrows, first goes the place, then
// the name on the plate, and the search is left as a magnifier.
Item {
    id: bar
    required property var app
    property bool drawer: false          // the rail does not fit: its button goes first
    readonly property bool tight: width < 480
    readonly property bool wide: room >= 600
    readonly property bool open: wide || app.searchOpen || input.activeFocus || input.text !== ""
    readonly property real room: tools.x - 12
    readonly property real fieldX: field.x
    height: tight ? 40 : 48
    function focusSearch(t) { if (t) { input.text = t; app.setSearch(t); } input.forceActiveFocus(); input.cursorPosition = input.text.length; }
    function clearSearch() { input.text = ""; }

    Rectangle { anchors.fill: parent; color: Theme.mix(Theme.nav, "#000000", 0.28) }
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.lineA(0.08) }
    MouseArea { anchors.fill: parent; onPressed: bar.app.startSystemMove(); onDoubleClicked: bar.app.maximized = !bar.app.maximized }

    BarButton { id: menu; visible: bar.drawer; y: (bar.height - height) / 2; icon: "grid"; tip: qsTr("Sections"); onActivated: bar.app.drawerOpen = !bar.app.drawerOpen }
    Item {
        id: plate
        readonly property bool worded: bar.width >= 420
        visible: !(bar.open && !bar.wide)
        x: menu.visible ? menu.width + 4 : 0; width: worded ? name.implicitWidth + 84 : 58; height: bar.height
        Shape { anchors.fill: parent; ShapePath { strokeWidth: -1; fillColor: Theme.red; PathSvg { path: "M0 0 H" + plate.width + " L" + (plate.width - 18) + " " + bar.height + " H0 Z" } } }
        VIcon { x: plate.worded ? 20 : 12; anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: bar.tight ? 18 : 22; color: Theme.nav }
        Text { id: name; visible: plate.worded; x: 52; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 2; text: qsTr("Settings").toUpperCase(); color: Theme.redText; font.family: Theme.display; font.pixelSize: bar.tight ? 26 : 32 }
    }
    Row {
        id: trail
        visible: plate.visible
        x: plate.x + plate.width + 6; height: parent.height; spacing: 8
        readonly property real avail: (bar.open ? field.x : tools.x) - x - 12
        BarButton { visible: bar.app.canBack; anchors.verticalCenter: parent.verticalCenter; icon: "back"; tip: qsTr("Back (Alt+←)"); onActivated: bar.app.actions.act("back") }
        BarButton { visible: bar.app.canForward; anchors.verticalCenter: parent.verticalCenter; icon: "forward"; tip: qsTr("Forward (Alt+→)"); onActivated: bar.app.actions.act("forward") }
        VIcon { visible: here.visible; anchors.verticalCenter: parent.verticalCenter; name: "tri"; size: 12; color: Theme.creamA(0.8) }
        Text { id: here; readonly property real most: trail.avail - (bar.app.canBack ? 44 : 0) - (bar.app.canForward ? 44 : 0) - 22; visible: most >= 70; width: Math.min(implicitWidth, most); elide: Text.ElideRight; anchors.verticalCenter: parent.verticalCenter; text: Pages.displayTitle(bar.app.pageMeta, bar.app.be.hw).toUpperCase(); color: Theme.creamA(0.85); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 1 }
    }

    Rectangle {
        id: field
        visible: bar.open
        width: bar.wide ? Math.min(360, bar.room * 0.38) : Math.max(60, bar.room - (menu.visible ? menu.width + 8 : 10)); height: 30
        x: bar.room - width; anchors.verticalCenter: parent.verticalCenter
        color: Theme.lineA(input.activeFocus ? 0.08 : 0.05); border.width: 1; border.color: input.activeFocus ? Theme.creamA(0.7) : Theme.lineA(0.14)
        VIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: "search"; size: 13; color: Theme.creamA(0.75) }
        TextInput {
            id: input
            x: 32; width: parent.width - 32 - (text || !keys.visible ? 32 : keys.width + 12); anchors.verticalCenter: parent.verticalCenter
            clip: true; selectByMouse: true
            color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText
            font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium
            onTextChanged: if (bar.app.searchText !== text) bar.app.setSearch(text)
            onAccepted: bar.app.openSearchResult()
            Keys.onEscapePressed: { text = ""; bar.app.closeSearch(); }
            Keys.onDownPressed: bar.app.stepSearch(1)
            Keys.onUpPressed: bar.app.stepSearch(-1)
            Accessible.role: Accessible.EditableText; Accessible.name: qsTr("Search settings…")
            Text { visible: !input.text && !input.preeditText; anchors.verticalCenter: parent.verticalCenter; width: parent.width; elide: Text.ElideRight; text: qsTr("Search settings…").replace("…", "").toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 0.8 }
        }
        Rectangle {
            id: keys
            visible: !input.text && !input.activeFocus && field.width >= 240
            anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter
            width: combo.implicitWidth + 10; height: 18; color: Theme.lineA(0.04); border.width: 1; border.color: Theme.lineA(0.14)
            Text { id: combo; anchors.centerIn: parent; text: "Ctrl+F"; color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 0.4 } // untranslated
        }
        BarButton { visible: input.text !== ""; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; height: 28; icon: "close"; onActivated: { input.text = ""; bar.app.closeSearch(); } }
    }

    Row {
        id: tools
        anchors.right: parent.right; anchors.rightMargin: bar.tight ? 2 : 8; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        BarButton { visible: !bar.open; anchors.verticalCenter: parent.verticalCenter; icon: "search"; tip: qsTr("Search settings…"); onActivated: bar.focusSearch() }
        BarButton { anchors.verticalCenter: parent.verticalCenter; visible: bar.app.canUndo && bar.width >= 420; icon: "undo"; tip: qsTr("Undo (Ctrl+Z)"); onActivated: bar.app.actions.act("undo") }
        BarButton { id: more; anchors.verticalCenter: parent.verticalCenter; icon: "more"; tip: qsTr("More options"); onActivated: bar.app.openPick(more, Menus.pageMore(bar.app), true) }
        WindowButton { visible: bar.width >= 360; kind: "full"; scale: 0.8; onClicked: bar.app.maximized = !bar.app.maximized }
        WindowButton { kind: "close"; onClicked: bar.app.quit() }
    }
}
