import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Themes in NakarOS: what is worth seeing first, then a page for each kind and one for each piece.
Item {
    id: face
    required property var app
    readonly property Item behind: shell.behind
    readonly property bool slim: width < 900
    readonly property real foot: Theme.rim + (nav.shown ? nav.height + Theme.rim : 0)
    readonly property string page: app.piece ? "piece" : app.query.trim() ? "search" : app.page
    readonly property var tabs: [
        { id: "discover", label: qsTr("Discover"), icon: "star" }, { id: "theme", label: qsTr("Themes"), icon: "palette" },
        { id: "wallpaper", label: qsTr("Wallpapers"), icon: "image" }, { id: "lock", label: qsTr("Lock screen", "noun"), icon: "lock" },
        { id: "social", label: qsTr("Social"), icon: "people" }]
    function focusSearch(t) { find.start(); if (t) find.text = t; }
    function toStart() { for (const l of [discover, kind, circle, entry, search]) if (l.item) l.item.toTop(); }

    Shell {
        id: shell
        Loader { id: discover; anchors.fill: parent; active: face.app.ready; visible: face.page === "discover"; sourceComponent: Discover { app: face.app; foot: face.foot } }
        Loader { id: kind; anchors.fill: parent; active: face.app.ready && face.pageIsKind; sourceComponent: KindPage { app: face.app; kind: face.app.page; foot: face.foot } }
        Loader { id: circle; anchors.fill: parent; active: face.app.ready && face.page === "social"; sourceComponent: Social { app: face.app; foot: face.foot } }
        Loader { id: search; anchors.fill: parent; active: face.page === "search"; sourceComponent: Search { app: face.app; foot: face.foot } }
        Loader { id: entry; anchors.fill: parent; active: face.page === "piece"; sourceComponent: Entry { app: face.app; piece: face.app.piece; foot: face.foot } }
        islands: [
            TopBar {
                win: face.app; behind: shell.behind
                icon: "palette"; back: !!face.app.piece || !!face.app.query.trim(); onBackClicked: face.app.back_()
                title: face.app.piece ? face.app.piece.name : qsTr("Themes")
                showTitle: !(face.width < 520 && find.open)
                Item {
                    visible: !face.slim && !face.app.piece
                    width: visible ? seg.implicitWidth + 8 : 0; height: 44
                    Glass { visible: !Theme.angular; anchors.fill: parent; behind: shell.behind }
                    Segments { id: seg; x: 4; y: 4; options: face.tabs; current: face.page; onPicked: id => face.app.go(id) }
                }
                tools: [
                    SearchPill {
                        id: find
                        visible: !face.app.piece
                        hint: qsTr("Search themes and wallpapers")
                        wide: Math.min(260, face.width * (face.width < 520 ? 0.5 : 0.26))
                        onTextChanged: if (text !== face.app.query) face.app.query = text
                        onAccepted: { if (face.app.found.length) face.app.open(face.app.found[0]); face.app.refocus(); }
                        onDone: face.app.refocus()
                        Connections { target: face.app; function onQueryChanged() { if (find.text !== face.app.query) find.text = face.app.query; } }
                    },
                    RoundButton {
                        id: add
                        visible: !face.app.piece
                        icon: "plus"; tip: qsTr("Add")
                        onClicked: face.app.menu.openFrom(add, [
                            { label: qsTr("Create a theme"), icon: "palette", act: "createTheme" },
                            { label: qsTr("Add a wallpaper"), icon: "image", act: "createWallpaper" },
                            { label: qsTr("Create a lock screen"), icon: "lock", act: "createLock" },
                            { sep: true },
                            { label: qsTr("Open from a file"), icon: "folder", key: "Ctrl+O", act: "import" }
                        ], true)
                    }
                ]
            },
            ActionBar {
                id: nav
                behind: shell.behind; shown: face.slim && !face.app.piece
                Segments { options: face.tabs; compact: true; mini: face.width < 460; pad: face.width < 360 ? 12 : 14; current: face.page; onPicked: id => face.app.go(id) }
            }
        ]
    }
    readonly property bool pageIsKind: ["theme", "wallpaper", "lock"].includes(page)
}
