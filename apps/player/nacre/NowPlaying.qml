import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Now playing: cover art and controls, with lyrics or queue beside it. Behind it, the tide rises with the track.
Item {
    id: page
    required property var win
    required property var lib
    property string cover: ""
    property string seed: ""
    property string panel: "queue"         // "lyrics", "queue", or nothing
    signal queueMenu(var it, int i, real x, real y)
    signal artistAsked()
    signal albumAsked()
    readonly property bool wide: width >= 860
    readonly property bool low: height < 520
    readonly property bool covered: !wide && panel !== ""        // narrow: the panel takes the cover art's spot
    readonly property bool failed: win.failed !== "" && win.failed === win.curPath
    readonly property alias queue: queue
    Item {
        id: main
        x: Theme.rim
        width: (page.wide && page.panel ? aside.x : page.width) - 2 * x
        y: Theme.under; height: page.height - y - Theme.rim
        readonly property real inner: Math.min(width, 460)
        Column {
            id: stack
            anchors.horizontalCenter: parent.horizontalCenter
            y: Math.max(0, (parent.height - height) / 2)
            width: main.inner; spacing: 0
            Item {
                id: frame
                readonly property real s: Math.min(main.inner, main.height - deck.height - 26)
                visible: !page.covered && s >= 90
                width: parent.width; height: visible ? s + 26 : 0
                FloatShadow { x: art.x + 6; y: 10; width: art.width - 12; height: art.height - 10 }
                RoundImage { id: art; anchors.horizontalCenter: parent.horizontalCenter; width: frame.s; height: width; radius: Math.min(34, width * 0.09); pixels: 800; source: page.cover; seed: page.seed; icon: "music" }
            }
            Item { visible: page.covered; width: 1; height: visible ? Math.max(0, main.height - deck.height) : 0 }
            Column {
                id: deck
                width: parent.width; spacing: 0
                Row {
                    width: parent.width
                    Column {
                        width: parent.width - like.width; spacing: 2
                        Say { width: parent.width; title: true; size: page.low || page.covered ? 21 : 27; text: page.win.shownTitle || qsTr("Nothing playing") }
                        Row {
                            width: parent.width; height: who.height
                            Say {
                                id: who
                                readonly property string name: page.win.tagArtist || (page.win.cur ? page.win.cur.artist || "" : "")
                                width: Math.min(implicitWidth, parent.width); size: 15; color: page.failed ? Theme.danger : hov.containsMouse ? Theme.accentText : Theme.muted
                                text: page.failed ? qsTr("Can't play this file") : name || (page.win.cur ? Format.ext(page.win.cur.path).toUpperCase() : "")
                                MouseArea { id: hov; anchors.fill: parent; enabled: who.name !== "" && !page.failed; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.artistAsked() }
                            }
                            Say {
                                visible: text !== "" && !page.failed && width > 40
                                width: Math.min(implicitWidth, parent.width - who.width); size: 15; color: hov2.containsMouse ? Theme.accentText : Theme.muted
                                text: { const a = page.win.tagAlbum || (page.win.cur ? page.win.cur.album || "" : ""); return a ? "  ·  " + a : ""; }
                                MouseArea { id: hov2; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: page.albumAsked() }
                            }
                        }
                    }
                    RoundButton { id: like; readonly property bool fav: page.win.isFav(page.win.curPath); size: 42; icon: fav ? "heartFill" : "heart"; ink: fav ? Theme.accentText : Theme.cream; tip: qsTr("Favorite  ·  D"); enabled: !!page.win.cur; onClicked: page.win.toggleFav() }
                }
                Item { width: 1; height: page.low ? 4 : 12 }
                Vessel { width: parent.width; thick: 8; live: false; enabled: page.win.player.seekable && !page.failed; value: page.win.player.duration > 0 ? page.win.pos / page.win.player.duration : 0; step: 0.02; onMoved: v => page.win.player.position = v * page.win.player.duration }
                Item {
                    width: parent.width; height: 18
                    Say { size: 12.5; quiet: true; text: Format.clock(page.win.pos) }
                    Say { anchors.right: parent.right; size: 12.5; quiet: true; text: page.win.player.duration > 0 ? "−" + Format.clock(page.win.player.duration - page.win.pos) : "" }
                }
                Item { width: 1; height: page.low ? 0 : 6 }
                Transport { win: page.win; full: true; big: page.low ? 54 : 66; anchors.horizontalCenter: parent.horizontalCenter; scale: Math.min(1, page.width / 340) }
                Item { visible: !page.low; width: 1; height: 8 }
                Row {
                    visible: !page.low
                    anchors.horizontalCenter: parent.horizontalCenter; spacing: 6
                    Sound { win: page.win; room: main.inner >= 300 ? 110 : 0 }
                    RoundButton { label: page.win.speedText(page.win.speed); on: page.win.speed !== 1; tip: qsTr("Speed  ·  [ and ]"); onClicked: page.win.stepSpeed(1, true) }
                }
            }
        }
    }
    // ── beside it: lyrics or queue ──
    Item {
        id: aside
        visible: page.panel !== "" && height >= 110
        objectName: page.wide ? "panel" : "wide"
        x: page.width - width - Theme.rim; y: Theme.under
        width: page.wide ? Math.round(page.width * 0.46) : page.width - 2 * Theme.rim
        height: page.wide ? page.height - y - Theme.rim : Math.max(0, main.y + stack.y + main.height - deck.height - y - 14)
        Slab { objectName: ""; anchors.fill: parent; radius: 26 }
        Lyrics { anchors.fill: parent; anchors.margins: 8; anchors.leftMargin: 18; visible: page.panel === "lyrics"; win: page.win; path: page.visible && page.panel === "lyrics" ? page.win.curPath : "" }
        Item {
            anchors.fill: parent; visible: page.panel === "queue"
            Say { id: head; x: 18; y: 14; title: true; size: 18; text: qsTr("Up next") }
            Say { anchors.left: head.right; anchors.leftMargin: 10; anchors.baseline: head.baseline; quiet: true; size: 13; text: page.win.upNext.length ? Format.plural(page.win.upNext.length, qsTr("song"), qsTr("songs")) : "" }
            Tracks {
                id: queue
                y: 48; width: parent.width; height: parent.height - y - 8
                win: page.win; small: true; canPick: false; movable: page.win.pool !== null
                songs: page.panel === "queue" ? page.win.upNext : []
                onPlayed: i => page.win.playNow(songs[i].path)
                onMoved: (a, b) => page.win.queueMove(a, b)
                onMenu: (it, i, x, y) => page.queueMenu(it, i, x, y)
            }
            Say { visible: !page.win.upNext.length; anchors.centerIn: parent; quiet: true; text: page.win.repeat === 1 ? qsTr("Starts over when finished") : qsTr("This is the last song") }
        }
    }
}
