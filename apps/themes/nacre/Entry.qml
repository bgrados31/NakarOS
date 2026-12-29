import QtQuick
import Nakar.Parts
import Nakar.Nacre

// One piece: how it looks by day and by night, what it is, and the one thing to do with it.
ScrollPage {
    id: page
    required property var app
    property var piece: null
    readonly property var p: piece || ({ kind: "theme", name: "" })
    readonly property var mine: app.mineOf(p)
    readonly property bool waiting: app.busy === p.kind + ":" + p.id
    readonly property bool twoSides: p.kind === "theme" ? !!p.meta && !!p.meta.hasDark : !!p.night
    property bool dark: app.dark
    readonly property var facts: {
        const l = [[qsTr("What it is"), ({ theme: qsTr("Theme"), wallpaper: qsTr("Wallpaper"), lock: qsTr("Lock screen", "noun") })[p.kind]]];
        l.push([qsTr("Made by"), p.author || qsTr("You")]);
        if (p.friend && p.friend !== "own" && p.friendName !== p.author) l.push([qsTr("Shared by"), p.friendName]);
        l.push([qsTr("Day and night"), twoSides ? qsTr("Yes, changes on its own") : qsTr("The same all day")]);
        if (!p.own && p.size > 0) l.push([qsTr("Download", "noun"), Format.human(p.size)]);
        if (!p.own) l.push([qsTr("Inside"), p.code ? qsTr("Includes code") : p.kind === "theme" ? qsTr("Only colors, images, and fonts") : qsTr("Only images")]);
        return l;
    }

    Duo {
        want: 440; aside: 380
        Item {
            width: parent.width; height: Math.round(width * 9 / 16)
            Loader { anchors.fill: parent; sourceComponent: page.p.kind === "theme" ? desk : page.p.kind === "lock" && page.p.style ? lock : photo }
            Component { id: desk; ThemeScene { live: false; studio: true; islands: !(page.p.meta && page.p.meta.angular); darkMode: page.dark; meta: page.p.meta } }
            Component { id: lock; LockScene { dark: page.dark; style: page.p.style; pal: page.app.pal; person: "Ana"; back: (page.dark && page.p.night ? page.p.night : page.p.day) || (page.p.own ? page.app.back : "") } } // untranslated
            Component { id: photo; RoundImage { readonly property string at: String(page.dark && page.p.night ? page.p.night : page.p.day || ""); radius: Theme.r(20); pixels: 1600; seed: page.p.name; source: !at ? "" : at.indexOf("://") >= 0 ? at : Format.url(at) } }
        }
        side: Item {
            width: parent.width; height: Math.max(body.height + 48, 0)
            Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
            Column {
                id: body
                x: 24; y: 24; width: parent.width - 48; spacing: 16
                Column {
                    width: parent.width; spacing: 4
                    Say { width: parent.width; title: true; size: 26; text: page.p.name }
                    Say { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; quiet: true; lineHeight: 1.2; text: page.p.about || "" }
                }
                Segments {
                    visible: page.twoSides
                    options: [{ id: "day", label: qsTr("Day"), icon: "sun" }, { id: "night", label: qsTr("Night"), icon: "moon" }]
                    current: page.dark ? "night" : "day"; onPicked: id => page.dark = id === "night"
                }
                Row {
                    width: parent.width; spacing: 8
                    RoundButton {
                        id: main
                        size: 42; filled: enabled
                        soft: true
                        readonly property bool take: !page.p.own && (!page.mine || page.p.newer)
                        enabled: !page.waiting && !(page.mine && page.mine.on && !take)
                        icon: page.waiting ? "clock" : take ? "download" : "check"
                        label: page.waiting ? (page.app.progress > 0 ? qsTr("Getting it… %1 %").arg(page.app.progress) : qsTr("Getting it…")) : take ? (page.p.newer ? qsTr("Update") : page.p.friend === "own" ? qsTr("Bring it back") : qsTr("Get it")) : page.mine && page.mine.on ? qsTr("In use") : qsTr("Use it")
                        onClicked: take ? page.app.get(page.p) : page.app.use(page.mine)
                    }
                    RoundButton { visible: page.p.own && page.p.kind === "theme" && !!page.p.mine; size: 42; soft: true; icon: "brush"; label: qsTr("Edit"); onClicked: page.app.edit(page.p) }
                    RoundButton { id: more; readonly property var list: page.p.own ? page.app.moreMenu(page.p) : []; visible: list.length > 0; size: 42; soft: true; icon: "more"; tip: qsTr("More"); onClicked: page.app.menu.openFrom(more, list, true) }
                }
                Toggle {
                    visible: page.p.kind === "lock" && !!page.p.own && !!page.p.on && String(page.p.id).startsWith("theme:") && page.app.signing.can
                    x: -10; width: parent.width + 20; text: qsTr("Also when signing in"); hint: qsTr("It asks for an administrator’s password. What is seen there stays the same even if the theme changes")
                    on: page.app.signing.on; enabled: page.app.busy === ""; onToggled: page.app.signIn(!page.app.signing.on)
                }
                Column {
                    width: parent.width; spacing: 12
                    Repeater {
                        model: page.facts
                        Item {
                            required property var modelData
                            width: parent.width; height: 20
                            Say { id: what; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 13; text: parent.modelData[0] }
                            Say { anchors.verticalCenter: parent.verticalCenter; anchors.right: parent.right; width: Math.min(implicitWidth, parent.width - what.width - 16); size: 13.5; strong: 600; text: parent.modelData[1] }
                        }
                    }
                }
            }
        }
    }
    Section {
        visible: !!page.p.friend && page.p.versions.length > 0
        title: qsTr("Versions")
        Repeater {
            model: page.p.versions || []
            FieldRow {
                id: row
                required property var modelData
                readonly property bool here: page.p.have === modelData.version
                text: qsTr("Version %1").arg(modelData.version); hint: modelData.notes || ""
                value: here ? qsTr("You have it") : new Date(modelData.time).toLocaleDateString(Qt.locale(), Locale.ShortFormat)
                RoundButton { visible: (!!page.p.here || page.p.friend === "own") && !row.here; soft: true; icon: "download"; label: qsTr("Get it"); enabled: !page.waiting; onClicked: page.app.get(page.p, row.modelData.version) }
            }
        }
    }
    PieceGrid {
        app: page.app; rows: 1; title: qsTr("More like this")
        list: page.app.all.filter(x => x.kind === page.p.kind && !(x.id === page.p.id && x.own === page.p.own) && !(!x.own && x.here) && !(page.mine && x === page.mine))
    }
}
