import QtQuick
import Nakar.Parts
import "../nacre" as Nacre

// Music in angular themes: the bar with the plate, the page, the player always below and, over them, the open player. Home, the library, the lists
// and the player are its own; the radios, the podcasts, the search and the smallest window are the round ones, drawn with this shape.
Item {
    id: face
    required property var app
    readonly property Item behind: pages
    readonly property real middleX: width / 2
    readonly property int pad: width < 700 ? 16 : 36
    readonly property bool mini: app.miniMode
    readonly property bool wide: app.nowPlaying && !mini
    readonly property string shown: mini ? "mini" : app.detail ? "list" : app.searching ? "search" : app.page
    readonly property int foot: player.visible ? player.height : 0
    property string panel: ""
    function toastY(h) { return height - h - (wide || mini ? 24 : foot + 16); }
    function focusSearch(t) { bar.focusSearch(t); }
    Component.onCompleted: if (app.libSection === "likes") app.libSection = "all"

    Item {
        id: pages
        anchors.fill: parent
        visible: !face.wide || view.opacity < 1
        Streaks { anchors.fill: parent }
        component Own: Loader { x: 0; y: 56; width: pages.width; height: pages.height - 56 }
        // the round pages leave 56 px for a bar and 16 at the sides
        component Round: Loader { x: face.pad - 16; y: 8; width: pages.width - 2 * x; height: pages.height - y }
        Own { active: face.app.ready && face.shown === "start"; sourceComponent: HomePage { app: face.app; pad: face.pad; foot: face.foot; onQueueAsked: face.panel = "queue" } }
        Own { active: face.shown === "library"; sourceComponent: LibraryPage { app: face.app; pad: face.pad; foot: face.foot } }
        Own { active: face.shown === "list"; sourceComponent: ListPage { app: face.app; pad: face.pad; foot: face.foot } }
        Round { active: face.shown === "radios"; sourceComponent: Nacre.Radios { app: face.app; foot: face.foot + 16 } }
        Round { active: face.shown === "podcasts"; sourceComponent: Nacre.Podcasts { app: face.app; foot: face.foot + 16 } }
        Round { active: face.shown === "search"; sourceComponent: Nacre.Search { app: face.app; foot: face.foot + 16 } }
        Loader { anchors.fill: parent; active: face.mini; sourceComponent: Nacre.Mini { app: face.app } }
    }
    PlateBar { id: bar; app: face.app; visible: !face.wide && !face.mini; width: parent.width }
    PlayerBar { id: player; app: face.app; behind: pages; overlay: face; visible: !face.wide && !face.mini; panel: face.panel; anchors.bottom: parent.bottom; width: parent.width; onPanelPicked: id => face.panel = id }
    SidePanel { app: face.app; shown: face.wide || face.mini ? "" : face.panel; x: parent.width - width; y: bar.height; width: Math.min(400, parent.width); height: parent.height - y - player.height; onPicked: id => face.panel = id }
    Loader { id: view; anchors.fill: parent; active: face.wide; sourceComponent: NowView { app: face.app } }
}
