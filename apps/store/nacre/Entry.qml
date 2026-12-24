import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus
import "../FormatStore.js" as FS

// Everything about an app: what it is, screenshots, what it can access on your computer, what is new, and similar apps.
ScrollPage {
    id: page
    required property var app
    readonly property var d: app.detail || app.detailCard || ({})
    readonly property var inst: d.installed || app.installedMap[d.id] || null
    readonly property var act: app.actionState(d)
    readonly property var perms: d.permissions || null
    readonly property var shots: d.captures || []
    readonly property bool wide: room >= 860
    readonly property var data_: {
        const x = d, u = inst, l = [];
        if (!app.detail) return l;
        l.push([qsTr("Source"), FS.originLabel(x.origin)]);
        if (x.version || u && u.version) l.push([qsTr("Version"), u && u.version || x.version]);
        if (x.age) l.push([qsTr("Age rating"), x.age.label]);
        if (u && u.size > 0) l.push([qsTr("Size"), FS.human(u.size)]);
        else if (x.installedBytes > 0) l.push([qsTr("Install size"), FS.human(x.installedBytes)]);
        if (!u && x.download > 0) l.push([qsTr("Download", "noun"), FS.human(x.download)]);
        if (u && FS.textUsage(u)) l.push([qsTr("Usage"), FS.textUsage(u)]);
        if (x.popularity > 0) l.push([qsTr("This month"), qsTr("%1 times").arg(FS.shortNum(x.popularity))]);
        if (x.license) l.push([qsTr("License"), FS.shortLicense(x.license)]);
        return l;
    }
    readonly property Columns facts: Columns { width: page.room; want: 165; least: 2 }
    readonly property bool warned: !!d.insecure || !!d.runtimeEol || !!d.notFree || d.origin === "nix"
    property bool all: false             // full description
    property string was: ""
    onDChanged: if ((d.id || "") !== was) { was = d.id || ""; all = false; reel.contentX = 0; toTop(); }

    // what is worth knowing: on the side, or above if there is no room
    component Notes: Column {
        visible: has; width: parent ? parent.width : 0; spacing: Theme.gutter
        readonly property bool has: page.warned
        Notice { visible: !!page.d.insecure; icon: "shield"; ink: Theme.danger; title: qsTr("Has known security flaws"); text: page.d.insecureNotice || qsTr("You will be asked to confirm before installing.") }
        Notice { visible: !!page.d.runtimeEol; icon: "info"; ink: Theme.gold; title: qsTr("Uses a runtime that is no longer updated"); text: qsTr("It still works, but no longer receives security fixes.") }
        Notice { visible: !!page.d.notFree && !page.d.insecure; icon: "lock"; ink: Theme.gold; text: qsTr("Not open source: only its author can see how it is built.") }
        Notice { visible: page.d.origin === "nix"; icon: "info"; ink: Theme.violet; text: qsTr("From Nix: installs just for you and can access your files.") }
    }
    component Fact: Column {
        id: fact
        property var what: ["", ""]
        spacing: 2
        Say { width: parent.width; quiet: true; size: 12; text: fact.what[0] }
        Say { width: parent.width; size: 14; strong: 640; text: fact.what[1] }
    }
    component Card: Item {
        id: box
        objectName: "wide"
        default property alias content: inside.data
        property string title: ""
        width: parent ? parent.width : 0; height: inside.height + 40
        Slab { anchors.fill: parent; radius: 26; objectName: "" }
        Column { id: inside; x: 20; y: 20; width: parent.width - 40; spacing: 12; Say { visible: text !== ""; width: parent.width; title: true; size: 18; text: box.title } }
    }

    // ── what it is, actions, and details ──
    Item {
        objectName: "wide"
        width: parent.width; height: Math.max(art.height, words.height + (page.wide ? buttons.height + 16 : 0), table.visible ? table.height : 0) + 48 + (stack ? 52 : 0)
        readonly property bool stack: width < 640
        Slab { anchors.fill: parent; radius: 26; objectName: "" }
        AppArt { id: art; x: 24; y: 24; width: parent.width < 420 ? 56 : page.wide ? 112 : 88; height: width; radius: width / 4; app: page.app; sourceUrl: page.d.icon || ""; fallbackText: page.d.name || "?" }
        Column {
            id: words
            anchors.left: art.right; anchors.leftMargin: page.wide ? 24 : 20
            y: parent.stack || page.wide ? 24 : (parent.height - height) / 2; width: (page.wide ? table.x : parent.stack ? parent.width : buttons.x) - x - 24; spacing: 3
            Row {
                width: parent.width; spacing: 8
                Say { width: Math.min(implicitWidth, parent.width - (sure.visible ? 30 : 0)); title: true; size: page.room < 420 ? 22 : 28; text: page.d.name || "" }
                VIcon { id: sure; visible: !!page.d.verified; anchors.verticalCenter: parent.verticalCenter; name: "shield"; size: 22; color: Theme.teal }
            }
            Say { visible: text !== ""; width: parent.width; size: 13.5; strong: 600; color: Theme.accentText; text: page.d.developer || "" }
            Say { width: parent.width; quiet: true; wrapMode: Text.Wrap; maximumLineCount: 2; lineHeight: 1.15; text: page.d.summary || "" }
        }
        Row {
            id: buttons
            x: page.wide ? words.x : parent.stack ? 24 : parent.width - width - 24
            y: page.wide ? words.y + words.height + 16 : parent.stack ? parent.height - height - 24 : (parent.height - height) / 2; spacing: 8
            RoundButton { size: 42; filled: page.act.kind !== "busy"; soft: true; icon: page.act.icon || ""; label: page.act.label || ""; enabled: !!page.act.can; onClicked: page.app.primaryAction(page.d) }
            RoundButton { visible: page.act.kind === "busy"; size: 42; soft: true; danger: true; icon: "close"; tip: qsTr("Cancel"); onClicked: page.app.cancelJob(page.act.job.jobId) }
            RoundButton { id: more; readonly property var list: Menus.appDetailMenu(page.app, page.d, page.inst); visible: list.length > 0; size: 42; soft: true; icon: "more"; tip: qsTr("More"); onClicked: page.app.menu.openFrom(more, list, true) }
        }
        // when there is room, details fill the right side
        Grid {
            id: table
            visible: page.wide
            anchors.right: parent.right; anchors.rightMargin: 24; anchors.verticalCenter: parent.verticalCenter
            width: page.wide ? Math.round(parent.width * 0.42) : 0; columns: 3; columnSpacing: 20; rowSpacing: 18
            Repeater { model: page.wide ? page.data_ : []; Fact { required property var modelData; width: (table.width - 40) / 3; what: modelData } }
        }
        Fill { visible: page.act.kind === "busy"; anchors.bottom: parent.bottom; anchors.bottomMargin: 2; x: 26; width: parent.width - 52; level: page.act.progress }
    }

    Notes { visible: has && !page.wide }

    // ── details, in cards if they do not fit above ──
    Item {
        visible: !page.wide && these.count > 0
        width: parent.width; height: page.facts.tall(these.count, 68)
        Repeater {
            id: these
            model: page.wide ? [] : page.data_
            Item {
                required property var modelData
                required property int index
                x: page.facts.cellX(index); y: page.facts.cellY(index, height); width: page.facts.w; height: 68
                Slab { anchors.fill: parent }
                Fact { x: 16; width: parent.width - 32; anchors.verticalCenter: parent.verticalCenter; what: parent.modelData }
            }
        }
    }

    // ── screenshots, what it does, and what is new; beside it, what it can access on your computer ──
    Duo {
        air: Theme.gutter; aside: 360; want: 860 - 360 - Theme.gutter
        alone: !(page.perms && page.perms.available) && !(page.wide && page.warned)
        Item {
            objectName: "wide"
            visible: page.shots.length > 0
            width: parent.width; height: Math.min(420, Math.round(tile * 9 / 16))
            // as many as fit, aligned line to line
            readonly property int fit: Math.max(1, Math.min(page.shots.length, Math.floor((width + Theme.gutter) / (460 + Theme.gutter))))
            readonly property real tile: Math.min(750, (width - Theme.gutter * (fit - 1)) / fit)
            Flickable {
                id: reel
                anchors.fill: parent
                contentWidth: strip.width; clip: true; boundsBehavior: Flickable.StopAtBounds; flickableDirection: Flickable.HorizontalFlick
                readonly property real step: parent.tile + Theme.gutter
                function go(d) { slide.to = Math.max(0, Math.min(contentWidth - width, (Math.round(contentX / step) + d) * step)); slide.restart(); }
                NumberAnimation { id: slide; target: reel; property: "contentX"; duration: Theme.plain ? 0 : 260; easing.type: Easing.OutCubic }
                Row {
                    id: strip
                    height: reel.height; spacing: Theme.gutter
                    Repeater {
                        model: page.shots
                        AppArt {
                            required property var modelData
                            required property int index
                            height: strip.height; width: reel.step - Theme.gutter
                            app: page.app; round: true; radius: 20; decodeWidth: 1100; fallbackIcon: "image"; sourceUrl: modelData.thumb || modelData.full || ""
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: page.app.openLightbox(page.shots, parent.index) }
                        }
                    }
                }
            }
            component Turn: RoundButton {
                id: turn
                size: 40; anchors.verticalCenter: parent.verticalCenter
                Rectangle { z: -1; anchors.fill: parent; radius: height / 2; color: Theme.fade(Theme.panel, 0.9); border.width: 1; border.color: Theme.creamA(0.1) }
            }
            Turn { x: 12; visible: reel.contentX > 4; icon: "back"; tip: qsTr("Previous"); onClicked: reel.go(-1) }
            Turn { x: parent.width - width - 12; visible: reel.contentX < reel.contentWidth - reel.width - 4; icon: "forward"; tip: qsTr("Next"); onClicked: reel.go(1) }
        }
        Card {
            title: qsTr("What it does")
            Say { id: about; width: parent.width; wrapMode: Text.Wrap; lineHeight: 1.35; maximumLineCount: page.all ? 9999 : 9; text: page.app.detail ? page.d.description || page.d.summary || "" : qsTr("One moment…") }
            RoundButton { visible: about.truncated || page.all; size: 32; soft: true; label: page.all ? qsTr("Read less") : qsTr("Read more"); onClicked: page.all = !page.all }
        }
        Card {
            visible: news.count > 0
            title: qsTr("What's new")
            Repeater {
                id: news
                model: (page.d.versions || []).slice(0, 3)
                Column {
                    required property var modelData
                    width: parent.width; spacing: 3
                    Item {
                        width: parent.width; height: name.height
                        Say { id: name; strong: 660; text: qsTr("Version %1").arg(modelData.version) }
                        Say { anchors.right: parent.right; anchors.baseline: name.baseline; quiet: true; size: 12.5; text: FS.dateShort(modelData.date) }
                    }
                    Say { visible: text !== ""; width: parent.width; quiet: true; wrapMode: Text.Wrap; maximumLineCount: 6; lineHeight: 1.25; size: 13; text: modelData.notes || "" }
                }
            }
        }
        side: [
            Notes { visible: has && page.wide },
            Card {
                id: side
                visible: !!page.perms && page.perms.available
                readonly property color ink: !page.perms || page.perms.trust === "medium" ? Theme.gold : page.perms.trust === "high" ? Theme.teal : Theme.danger
                title: qsTr("What it can access")
                Row {
                    width: parent.width; spacing: 12
                    VIcon { name: "shield"; size: 22; color: side.ink }
                    Column {
                        width: parent.width - 34; spacing: 2
                        Say { width: parent.width; strong: 660; color: side.ink; text: page.perms ? page.perms.label : "" }
                        Say { width: parent.width; quiet: true; size: 13; wrapMode: Text.Wrap; lineHeight: 1.2; text: page.perms ? page.perms.summary : "" }
                    }
                }
                Column {
                    x: -10; width: parent.width + 20
                    Repeater {
                        model: page.perms ? page.perms.items || [] : []
                        Loader {
                            id: perm
                            required property var modelData
                            width: parent.width
                            sourceComponent: modelData.editable ? can : told
                            Component { id: can; Toggle { text: perm.modelData.title; hint: perm.modelData.detail; on: !!perm.modelData.active; onToggled: page.app.togglePermission(page.d.id, perm.modelData.key, !perm.modelData.active) } }
                            Component {
                                id: told
                                Item {
                                    height: lines.height + 14
                                    Column {
                                        id: lines
                                        x: 10; y: 7; width: parent.width - 20; spacing: 1
                                        Say { width: parent.width; size: 13.5; strong: 580; text: perm.modelData.title }
                                        Say { width: parent.width; quiet: true; size: 12; wrapMode: Text.Wrap; text: perm.modelData.detail }
                                    }
                                }
                            }
                        }
                    }
                }
                RoundButton { visible: !!page.perms && page.perms.editable && page.perms.hasChanges; size: 34; soft: true; icon: "restore"; label: qsTr("Reset to defaults"); onClicked: page.app.resetPermissions(page.d.id) }
            }
        ]
    }
    Column {
        visible: (page.d.similar || []).length > 0
        width: parent.width
        SectionHead { width: parent.width; text: qsTr("Similar apps") }
        Cards { app: page.app; items: page.d.similar || [] }
    }
}
