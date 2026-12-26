import QtQuick
import Nakar.Parts
import Nakar.Files
import "../Menus.js" as Menus

// CONTENTS: location inside the archive, search and sort, and items below.
Item {
    id: page
    required property var app
    readonly property alias field: field
    readonly property alias view: field.view
    readonly property alias flat: field.flat
    readonly property alias groups: field.groups
    readonly property bool rows: app.viewMode === "list"
    readonly property bool roomy: width >= 640
    function rectOf(e) { return field.rectOf(e); }
    function scrollTo(y) { field.scrollTo(y); }
    function ensure(p) { field.ensure(p); }
    function middle(e) { return field.middle(e); }
    function find(t) { search.input.forceActiveFocus(); if (t) search.input.insert(search.input.cursorPosition, t); }

    Item {
        id: head
        width: parent.width; height: 34
        Row {
            id: trail
            readonly property var steps: page.app.mode === "open" && !page.app.query ? page.app.crumbs.slice(1) : []
            anchors.verticalCenter: parent.verticalCenter; spacing: 10
            width: Math.min(implicitWidth, tools.x - 16); clip: true
            Text { visible: trail.steps.length > 0 || implicitWidth <= tools.x - 16; text: page.app.mode === "make" ? qsTr("To compress").toUpperCase() : page.app.mode === "home" ? qsTr("At hand").toUpperCase() : qsTr("Contents").toUpperCase(); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: 1 }
            Repeater {
                model: trail.steps.length ? [{ label: qsTr("Home"), path: "/" }].concat(trail.steps) : []
                Row {
                    id: step
                    required property var modelData
                    spacing: 10
                    Text { text: "/"; color: Theme.creamA(0.3); font.family: Theme.ui; font.pixelSize: 14 }
                    Item {
                        width: word.width; height: word.height
                        TextLink { id: word; text: step.modelData.label.toUpperCase(); color: hovered || spot.containsDrag ? Theme.teal : Theme.creamA(0.7); font.pixelSize: 13; font.weight: Font.DemiBold; onClicked: page.app.navigate(step.modelData.path) }
                        DropSpot { id: spot; anchors.fill: parent; app: page.app; path: step.modelData.path; onWaited: page.app.navigate(path) }
                    }
                }
            }
        }
        Row {
            id: tools
            anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; spacing: 14
            PackField {
                id: search
                visible: page.app.mode === "open" && !!page.app.pack.info
                width: page.roomy ? 200 : 130; height: 28; anchors.verticalCenter: parent.verticalCenter
                hint: qsTr("Search")
                onTextChanged: page.app.query = text
                onAccepted: page.app.refocus(true); onCancelled: { text = ""; page.app.refocus(); }
                Connections { target: page.app; function onQueryChanged() { if (search.text !== page.app.query) search.text = page.app.query; } }
                input.Keys.onDownPressed: page.app.refocus(true)
            }
            Chips {
                visible: page.roomy && page.app.mode !== "home"
                width: 210; anchors.verticalCenter: parent.verticalCenter
                options: [{ id: "name", label: qsTr("Name").toUpperCase() }, { id: "size", label: qsTr("Size").toUpperCase() }, { id: "type", label: qsTr("Type").toUpperCase() }]
                current: page.app.sort.replace("-desc", "")
                onPicked: id => page.app.sortByColumn(id)
            }
            TextLink {
                visible: page.app.mode === "open" && page.app.listing.total > 0
                anchors.verticalCenter: parent.verticalCenter; font.pixelSize: 12
                color: hovered ? Theme.teal : Theme.creamA(0.7)
                text: page.app.sel.count === page.app.listing.total ? qsTr("Clear selection").toUpperCase() : qsTr("Select all").toUpperCase()
                onClicked: page.app.sel.count === page.app.listing.total ? page.app.sel.clear() : page.app.sel.all()
            }
            TextButton { visible: page.app.mode === "home"; height: 30; text: page.roomy ? qsTr("Open archive") : qsTr("Open"); filled: true; onClicked: page.app.actions.act("openPack") }
            TextButton { id: addHome; visible: page.app.mode === "home"; height: 30; text: page.roomy ? qsTr("Compress files") : qsTr("Compress"); onClicked: page.app.menu.openFrom(addHome, Menus.source(page.app), true) }
            ActionButton { id: addMake; visible: page.app.mode === "make"; height: 32; text: qsTr("Add").toUpperCase(); onClicked: page.app.menu.openFrom(addMake, Menus.source(page.app), true) }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.12) }
    }
    Field {
        id: field
        app: page.app
        anchors.fill: parent; anchors.topMargin: head.height
        pad: 6; headroom: 18; footroom: 14
        readonly property int most: Math.max(80, width - 2 * pad)
        readonly property int fits: Math.max(1, Math.floor((most + 12) / (182 * page.app.zoom)))
        centered: false; boxColor: Theme.teal
        cardW: page.rows ? most : Math.floor((most - (fits - 1) * 12) / fits); cardH: Math.round((page.rows ? 34 : 140) * page.app.zoom)
        colGap: page.rows ? 0 : 12; rowGap: page.rows ? 0 : 12
        titleH: page.app.mode === "home" ? 30 : 0; groupGap: 16
        cell: page.rows ? rowSlot : cardSlot
        heading: page.app.mode === "home" ? title : null
        Component { id: cardSlot; Slot { id: c; field: page.field; ItemCard { app: page.app; entry: c.entry } } }
        Component { id: rowSlot; Slot { id: r; field: page.field; ItemRow { app: page.app; entry: r.entry; cols: Layout.plates(Math.max(120, field.cardW - (page.app.mode === "home" ? 0 : 28))) } } }
        Component { id: title; Caption { required property var modelData; x: modelData.x; y: modelData.y; text: modelData.title.toUpperCase() + "  ·  " + modelData.count } }
    }
    Rectangle {
        visible: field.dropping
        anchors.fill: field; color: Theme.fade(Theme.teal, 0.06); border.width: 2; border.color: Theme.teal
        Text {
            anchors.centerIn: parent; width: parent.width - 24; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            text: page.app.mode === "open" ? qsTr("Drop to add them to the archive").toUpperCase() : page.app.mode === "make" ? qsTr("Drop to add them to the list").toUpperCase() : qsTr("Drop an archive to open it, or other files to compress them").toUpperCase()
            font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.Bold; font.letterSpacing: 2; color: Theme.teal; style: Text.Outline; styleColor: Theme.nav
        }
    }
    Column {
        anchors.centerIn: field; width: Math.min(field.width - 24, 480); spacing: 14
        visible: page.app.listing.ready && page.app.listing.total === 0
        EmptyPage { width: parent.width; title: page.app.emptyText[0] || qsTr("Nothing here"); line: page.app.emptyText[1] || qsTr("Open an archive or drop it in this window") }
        ActionButton { visible: page.app.pack.errorCode === "password"; anchors.horizontalCenter: parent.horizontalCenter; primary: true; text: qsTr("Enter password").toUpperCase(); onClicked: page.app.pack.load() }
    }
}
