import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Detail.js" as Detail
import "../Menus.js" as Menus

// Page header: on start, open or compress; with an archive, a jar filled to compressed size relative to uncompressed contents.
Item {
    id: head
    required property var app
    readonly property var pack: app.pack
    readonly property var i: pack.info
    readonly property bool shown: app.mode === "home" || (app.mode === "make" && app.make.items.length > 0) || (app.mode === "open" && !!i && app.dir === "/" && !app.query)
    width: parent ? parent.width : 0
    height: !shown ? 0 : app.mode === "home" ? cards.height + 24 : card.height + Theme.gutter

    // ── start page ──
    Grid {
        id: cards
        visible: head.app.mode === "home"
        width: parent.width; columns: width >= 520 ? 2 : 1; spacing: Theme.gutter
        component Big: Item {
            id: big
            property string icon: ""
            property string title: ""
            property string line: ""
            property bool strong: false
            signal clicked(Item from)
            width: (cards.width - (cards.columns - 1) * Theme.gutter) / cards.columns; height: cards.columns === 2 ? 148 : 96
            Slab { anchors.fill: parent; radius: 26; hot: mouse.containsMouse }
            Rectangle {
                id: spot
                x: 22; y: cards.columns === 2 ? 22 : (parent.height - height) / 2; width: 48; height: 48; radius: 24; color: big.strong ? Theme.red : Theme.fade(Theme.red, 0.16)
                VIcon { anchors.centerIn: parent; name: big.icon; size: 25; color: big.strong ? Theme.redText : Theme.accentText }
            }
            Column {
                x: cards.columns === 2 ? 22 : 86; width: parent.width - x - 18; spacing: 2
                y: cards.columns === 2 ? parent.height - height - 18 : (parent.height - height) / 2
                Say { width: parent.width; title: true; size: 19; text: big.title }
                Say { width: parent.width; quiet: true; size: 13; text: big.line }
            }
            MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: big.clicked(big) }
        }
        Big { icon: "archive"; strong: true; title: qsTr("Open archive"); line: "ZIP, 7Z, RAR, TAR, ISO…"; onClicked: head.app.actions.act("openPack") } // untranslated
        Big { icon: "plus"; title: qsTr("Compress files"); line: qsTr("Or drop them in this window"); onClicked: from => head.app.menu.openAt(from.mapToItem(null, 0, 0).x + 22, from.mapToItem(null, 0, from.height - 30).y, Menus.source(head.app)) }
    }

    // ── an archive, or what will be one ──
    Item {
        id: card
        visible: head.shown && head.app.mode !== "home"
        width: parent.width; height: 132
        Slab { objectName: "wide"; anchors.fill: parent; radius: 26 }
        readonly property bool make: head.app.mode === "make"
        readonly property var work: head.app.work
        readonly property var makeup: !visible || width < 720 ? [] : Detail.makeup(make ? head.app.make.items : Object.values(head.pack.nodes).filter(e => !e.isDir))
        Jar {
            id: jar
            visible: card.width >= 300
            x: 18; anchors.verticalCenter: parent.verticalCenter; width: 84; height: 98
            seed: card.make ? head.app.make.name : head.pack.name
            running: card.work.busy
            level: card.work.busy && card.work.level > 0 ? (card.make ? 1 - 0.5 * card.work.level : card.work.level) : card.make ? 1 : head.pack.ratio
            VIcon { anchors.centerIn: parent; name: head.i && head.i.encrypted && !card.make ? "lock" : "archive"; size: 34; color: Theme.creamA(0.82) }
        }
        Column {
            x: jar.visible ? 122 : 20; width: parent.width - x - 20 - (made.visible ? made.width + 24 : 0); anchors.verticalCenter: parent.verticalCenter; spacing: 4
            Say { width: parent.width; title: true; size: 25; elide: Text.ElideMiddle; text: card.make ? qsTr("Contents") : head.pack.name }
            Say {
                width: parent.width; size: 14; strong: 560
                text: card.make ? head.app.make.summary : head.i ? [Detail.formatName(head.i.format), Format.plural(head.i.files, qsTr("file"), qsTr("files")), head.i.folders ? Format.plural(head.i.folders, qsTr("folder"), qsTr("folders")) : ""].filter(x => x).join("  ·  ") : ""
            }
            Say {
                width: parent.width; quiet: true; size: 13
                text: card.make ? (head.app.make.total ? qsTr("%1 free on disk").arg(Format.human(head.app.make.total.free)) : qsTr("Counting…"))
                    : head.i ? (head.pack.ratio < 0.98 ? qsTr("%1 inside, %2 on disk: %3% smaller").arg(Format.human(head.i.size), Format.human(head.i.packed), String(Math.round(100 * (1 - head.i.packed / head.i.size)))) : qsTr("%1 inside, %2 on disk").arg(Format.human(head.i.size), Format.human(head.i.packed))) : ""
            }
            Row {
                visible: !card.make && tags.count > 0; topPadding: 3; spacing: 6
                Repeater {
                    id: tags
                    model: !head.i ? [] : [head.i.encrypted ? qsTr("Password protected") : "", head.i.parts.length > 1 ? qsTr("In %1 parts").arg(head.i.parts.length) : "", !head.i.canEdit ? qsTr("Extract-only") : ""].filter(x => x)
                    Rectangle { required property string modelData; width: tag.implicitWidth + 18; height: 22; radius: 11; color: Theme.fade(Theme.red, 0.14); Say { id: tag; anchors.centerIn: parent; size: 12; strong: 620; color: Theme.accentText; text: parent.modelData } }
                }
            }
        }
        // breakdown by type, weighted by size
        Column {
            id: made
            visible: card.makeup.length > 0
            anchors.right: parent.right; anchors.rightMargin: 24; anchors.verticalCenter: parent.verticalCenter
            width: Math.round(Math.min(460, card.width * 0.42)); spacing: 14
            Row {
                id: bar
                width: parent.width; height: 14; spacing: 3
                Repeater {
                    model: card.makeup
                    Rectangle { required property var modelData; width: Math.max(6, (bar.width - 9 * card.makeup.length) * modelData.part + 6); height: 14; radius: 5; color: made.ink(modelData.cat) }
                }
            }
            Grid {
                width: parent.width; columns: 3; columnSpacing: 12; rowSpacing: 8
                Repeater {
                    model: card.makeup
                    Row {
                        required property var modelData
                        width: (made.width - 24) / 3; spacing: 8
                        Rectangle { y: 4; width: 9; height: 9; radius: 5; color: made.ink(parent.modelData.cat) }
                        Column {
                            width: parent.width - 17; spacing: 1
                            Say { width: parent.width; size: 13; strong: 620; text: Theme.phrase(Kinds.info[modelData.cat].title) }
                            Say { width: parent.width; quiet: true; size: 12; text: Format.human(modelData.bytes) }
                        }
                    }
                }
            }
            function ink(cat) { return Theme.mix(Kinds.info[cat].tint, Theme.dark ? "#ffffff" : "#0b2a33", Theme.dark ? 0.1 : 0.16); }
        }
    }
}
