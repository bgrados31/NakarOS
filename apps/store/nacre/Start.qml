import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Entry page: a featured app, starter collections, sections, and most searched.
ScrollPage {
    id: page
    required property var app
    readonly property var home: app.homeData
    readonly property var spots: home.featured || []
    property int at: 0
    readonly property var spot: spots.length ? spots[Math.min(at, spots.length - 1)] : null
    readonly property Columns sets: Columns { width: page.room; want: 330 }
    readonly property Columns small: Columns { width: page.room; want: 190; least: 2; count: kinds.count }
    function tone(name) { return name === "teal" ? Theme.teal : name === "violet" ? Theme.violet : name === "gold" ? Theme.gold : Theme.accentText; }

    // ── an open collection ──
    Column {
        visible: !!page.app.activeCollection
        width: parent.width
        SectionHead { width: parent.width; text: page.app.activeCollection ? page.app.activeCollection.subtitle : "" }
        Cards { app: page.app; items: page.app.activeCollection ? page.app.activeCollection.items || [] : [] }
    }

    // ── featured: one, or two if they fit ──
    Item {
        id: stage
        visible: !!page.spot && !page.app.activeCollection
        readonly property int both: page.room >= 1100 && page.spots.length > 1 ? 2 : 1
        readonly property real each: Math.floor((width - (both - 1) * Theme.gutter) / both)
        width: parent.width; height: 268
        Repeater {
            model: stage.visible ? stage.both : 0
            Item {
                id: hero
                required property int index
                readonly property var spot: page.spots[(page.at + index) % page.spots.length] || ({})
                readonly property bool pictured: width >= 560
                readonly property var act: page.app.actionState(spot)
                x: index ? stage.width - width : 0; width: stage.each; height: stage.height
                Slab { anchors.fill: parent; radius: 26; hot: over.containsMouse }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.app.openApp(hero.spot) }
                Column {
                    x: 24; anchors.verticalCenter: parent.verticalCenter; spacing: 12
                    width: (hero.pictured ? shot.x : parent.width) - x - 24
                    AppArt { width: 64; height: 64; radius: 16; app: page.app; sourceUrl: hero.spot.icon || ""; fallbackText: hero.spot.name || "" }
                    Column {
                        width: parent.width; spacing: 4
                        Say { width: parent.width; title: true; size: 26; text: hero.spot.name || "" }
                        Say { width: parent.width; quiet: true; wrapMode: Text.Wrap; maximumLineCount: 2; lineHeight: 1.15; text: hero.spot.summary || "" }
                    }
                    RoundButton { size: 40; filled: hero.index === 0; soft: true; icon: hero.act.icon || "download"; label: hero.act.label || ""; enabled: !!hero.act.can; onClicked: page.app.primaryAction(hero.spot) }
                }
                AppArt {
                    id: shot
                    visible: hero.pictured
                    x: parent.width - width - 16; y: 16; height: parent.height - 32; width: Math.min(parent.width * 0.54, height * 16 / 9)
                    app: page.app; round: true; radius: 14; decodeWidth: 1000; fallbackIcon: "image"; sourceUrl: hero.spot.capture || ""
                }
                Item {
                    visible: hero.index === stage.both - 1 && page.spots.length > stage.both
                    anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.rightMargin: hero.pictured ? 24 : 16; anchors.bottomMargin: hero.pictured ? 24 : 16
                    width: turn.width; height: turn.height
                    Rectangle { visible: hero.pictured; anchors.fill: parent; radius: height / 2; color: Theme.fade(Theme.panel, 0.86) }
                    Row {
                        id: turn
                        RoundButton { icon: "back"; tip: qsTr("Previous"); onClicked: page.at = (page.at + page.spots.length - 1) % page.spots.length }
                        RoundButton { icon: "forward"; tip: qsTr("Next"); onClicked: page.at = (page.at + 1) % page.spots.length }
                    }
                }
            }
        }
    }

    // ── to start ──
    Column {
        visible: !page.app.activeCollection && packs.count > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Getting started") }
        Item {
            width: parent.width; height: page.sets.tall(packs.count, 132)
            Repeater {
                id: packs
                model: page.home.collections || []
                Item {
                    id: pack
                    required property var modelData
                    required property int index
                    readonly property color ink: page.tone(modelData.accent)
                    x: page.sets.cellX(index); y: page.sets.cellY(index, height); width: page.sets.w; height: 132
                    Slab { anchors.fill: parent; hot: over.containsMouse }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.app.openCollection(pack.modelData) }
                    Rectangle {
                        x: 16; y: 16; width: 40; height: 40; radius: 13; color: Theme.fade(pack.ink, 0.16)
                        VIcon { anchors.centerIn: parent; name: pack.modelData.icon || "app"; size: 21; color: pack.ink }
                    }
                    Column {
                        x: 68; y: 16; width: parent.width - x - 16; height: 40
                        Say { width: parent.width; size: 15; strong: 660; text: pack.modelData.title }
                        Say { width: parent.width; quiet: true; size: 12.5; text: pack.modelData.subtitle }
                    }
                    Row {
                        x: 16; y: 76; spacing: 8
                        Repeater {
                            model: (pack.modelData.items || []).slice(0, Math.floor((pack.width - 24) / 48))
                            AppArt { required property var modelData; width: 40; height: 40; radius: 11; app: page.app; sourceUrl: modelData.icon || ""; fallbackText: modelData.name }
                        }
                    }
                }
            }
        }
    }

    // ── by section ──
    Column {
        visible: !page.app.activeCollection && kinds.count > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Categories") }
        Item {
            width: parent.width; height: page.small.tall(kinds.count, 56)
            Repeater {
                id: kinds
                model: (page.home.categories || []).filter(c => c.total > 0)
                Item {
                    id: kind
                    required property var modelData
                    required property int index
                    x: page.small.cellX(index); y: page.small.cellY(index, height); width: page.small.w; height: 56
                    Slab { anchors.fill: parent; hot: into.containsMouse }
                    MouseArea { id: into; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { page.app.go("explore"); page.app.pickCategory(kind.modelData.key); } }
                    VIcon { id: sign; x: 16; anchors.verticalCenter: parent.verticalCenter; name: kind.modelData.icon || "grid"; size: 20; color: Theme.accentText }
                    Say { anchors.left: sign.right; anchors.leftMargin: 12; anchors.right: total.left; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; strong: 600; text: kind.modelData.name }
                    Say { id: total; anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12.5; text: kind.modelData.total }
                }
            }
        }
    }

    // ── most searched ──
    Column {
        visible: !page.app.activeCollection && (page.home.popular || []).length > 0
        width: parent.width
        SectionHead { width: parent.width; text: page.home.offline ? qsTr("Verified") : qsTr("Most popular") }
        Cards { app: page.app; items: (page.home.popular || []).slice(0, 12) }
    }

    Notice {
        visible: !page.app.activeCollection
        objectName: "edge"; width: page.sets.wide(Math.min(2, page.sets.n))
        icon: "folder"; ink: Theme.accentText
        title: qsTr("Downloaded an app from the web?")
        text: qsTr("Open it here or drop it onto the window. If it's for Windows, we'll show you what to use instead.")
        action: qsTr("Choose file")
        onClicked: page.app.chooseFile()
    }
}
