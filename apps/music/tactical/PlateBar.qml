import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import "../Menus.js" as Menus

// The bar: the plate with the name, the sections with the open one between marks, the search, where the music comes from and the window's buttons.
// The search takes what the sections leave; when there is no room it is a sight that opens it over them.
Item {
    id: bar
    required property var app
    readonly property bool compact: width < 700
    readonly property bool narrow: width < 1000
    readonly property real room: (source.visible ? source.x - 18 : tools.x - 12) - (tabs.x + tabs.implicitWidth + 20)
    readonly property bool fits: room >= 150
    readonly property bool open: !fits && (input.activeFocus || input.text !== "")
    height: 56
    function focusSearch(t) { input.forceActiveFocus(); if (t) input.text += t; input.cursorPosition = input.text.length; }

    Rectangle { anchors.fill: parent; color: Theme.fade(Theme.mix(Theme.nav, "#000000", 0.28), 0.97) }
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.08) }
    MouseArea { anchors.fill: parent; onPressed: bar.app.startSystemMove(); onDoubleClicked: bar.app.maximized = !bar.app.maximized }

    Item {
        id: plate
        width: bar.compact ? 76 : bar.narrow ? 196 : Math.max(236, name.implicitWidth + 116); height: parent.height
        Shape { anchors.fill: parent; ShapePath { strokeWidth: -1; fillColor: Theme.red; PathSvg { path: "M0 0 H" + plate.width + " L" + (plate.width - 24) + " 56 H0 Z" } } }
        VIcon { x: bar.compact ? 18 : 24; anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: 26; color: Theme.nav }
        Words { id: name; visible: !bar.compact; x: 62; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 2; big: true; text: qsTr("Music").toUpperCase(); color: Theme.redText; font.pixelSize: bar.narrow ? 32 : 38 }
    }
    Row {
        id: tabs
        visible: !bar.open
        x: plate.width + (bar.compact ? 8 : 26); height: parent.height; spacing: bar.compact ? 0 : 6
        transformOrigin: Item.Left; scale: bar.fits ? 1 : Math.min(1, (sight.x - 4 - x) / Math.max(1, implicitWidth))
        Repeater {
            model: Menus.mainTabs()
            Item {
                id: tab
                required property var modelData
                readonly property bool on: bar.app.page === modelData.id && !bar.app.searching
                width: word.implicitWidth + (bar.compact ? 34 : 50); height: 56
                Accessible.role: Accessible.PageTab; Accessible.name: modelData.label
                Rectangle {
                    anchors.fill: parent; opacity: over.containsMouse && !tab.on ? 1 : 0
                    gradient: Gradient { GradientStop { position: 0; color: Theme.lineA(0) } GradientStop { position: 1; color: Theme.lineA(0.09) } }
                    Behavior on opacity { NumberAnimation { duration: 140 } }
                }
                Rectangle { visible: !tab.on; anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; width: over.containsMouse ? word.width + 8 : 0; height: 2; color: Theme.creamA(0.6); Behavior on width { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } } }
                Words { id: word; anchors.centerIn: parent; anchors.verticalCenterOffset: 2; big: true; text: tab.modelData.label.toUpperCase(); color: tab.on ? Theme.gold : over.containsMouse ? Theme.white : Theme.cream; font.pixelSize: bar.compact ? 22 : 26; font.letterSpacing: 1 }
                Words { visible: tab.on; anchors.right: word.left; anchors.rightMargin: bar.compact ? 3 : 6; anchors.verticalCenter: parent.verticalCenter; text: "»"; color: Theme.gold; font.pixelSize: 16; font.weight: Font.Bold } // untranslated
                Words { visible: tab.on; anchors.left: word.right; anchors.leftMargin: bar.compact ? 3 : 6; anchors.verticalCenter: parent.verticalCenter; text: "«"; color: Theme.gold; font.pixelSize: 16; font.weight: Font.Bold } // untranslated
                Rectangle { visible: tab.on; anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; width: word.width + 8; height: 3; color: Theme.gold }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bar.app.go(tab.modelData.id) }
            }
        }
    }
    Rectangle {
        id: box
        visible: bar.fits || bar.open
        x: bar.open ? plate.width + 10 : (source.visible ? source.x - 18 : tools.x - 12) - width; anchors.verticalCenter: parent.verticalCenter
        width: bar.open ? tools.x - 12 - x : Math.min(330, bar.room); height: 36
        color: Theme.fade(over.hovered && !input.activeFocus ? Theme.tile : Theme.panel, 0.95); border.width: 1; border.color: Theme.creamA(input.activeFocus ? 0.5 : over.hovered ? 0.3 : 0.1)
        HoverHandler { id: over; cursorShape: Qt.IBeamCursor }
        VIcon { x: 12; anchors.verticalCenter: parent.verticalCenter; name: "crosshair"; size: 14; color: input.text ? Theme.red : Theme.muted }
        BarButton { visible: input.text !== ""; anchors.right: parent.right; anchors.rightMargin: 2; anchors.verticalCenter: parent.verticalCenter; icon: "close"; tip: qsTr("Clear"); onActivated: bar.app.clearSearch() }
    }
    TextInput {
        id: input
        x: box.x + 34; width: Math.max(0, box.width - 72); anchors.verticalCenter: parent.verticalCenter
        opacity: box.visible ? 1 : 0; clip: true; selectByMouse: true
        color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.Medium
        Accessible.role: Accessible.EditableText; Accessible.name: qsTr("Search music, radio, or podcasts")
        onTextChanged: if (text !== bar.app.query) bar.app.setQuery(text)
        onAccepted: { const l = bar.app.searchSongs || []; if (l.length) bar.app.playList(l, 0, qsTr("Search results"), "search"); else bar.app.refocus(); }
        Keys.onEscapePressed: bar.app.clearSearch()
        Connections { target: bar.app; function onQueryChanged() { if (input.text !== bar.app.query) input.text = bar.app.query; } }
        Words { visible: !input.text && !input.preeditText; anchors.verticalCenter: parent.verticalCenter; width: parent.width; text: qsTr("Search:"); color: Theme.muted; font.pixelSize: 14 }
    }
    BarButton { id: sight; visible: !bar.fits && !bar.open; anchors.right: tools.left; anchors.verticalCenter: parent.verticalCenter; icon: "crosshair"; tip: qsTr("Search music, radio, or podcasts"); onActivated: bar.focusSearch("") }
    Row {
        id: source
        visible: bar.width >= 1240
        anchors.right: tools.left; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; spacing: 8
        Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 8; height: 8; rotation: 45; color: bar.app.offline ? Theme.red : Theme.teal }
        Words { anchors.verticalCenter: parent.verticalCenter; text: (bar.app.offline ? qsTr("Offline") : bar.app.currentTrack ? Menus.sourceLabel(bar.app.currentTrack.source) : qsTr("Online")).toUpperCase(); color: Theme.muted; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 1.5 }
    }
    Row {
        id: tools
        anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
        BarButton { anchors.verticalCenter: parent.verticalCenter; visible: bar.width >= 620; icon: "sliders"; lit: !!(bar.app.audioSettings.eqEnabled || (bar.app.audioSettings.crossfadeMs || 0) > 0); tip: qsTr("Sound & equalizer"); onActivated: bar.app.openAudioDialog() }
        BarButton { id: more; anchors.verticalCenter: parent.verticalCenter; icon: "more"; tip: qsTr("More options"); onActivated: bar.app.menu.openFrom(more, Menus.moreMenu(bar.app), true) }
        WindowButton { visible: bar.width >= 560; kind: "full"; scale: 0.8; onClicked: bar.app.maximized = !bar.app.maximized }
        WindowButton { onClicked: bar.app.quit() }
    }
}
