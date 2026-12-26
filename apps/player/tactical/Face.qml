import QtQuick
import Nakar.Parts

// The Player face in angular themes: Home, and the player with cover art, name, and
// controls (Player), plus the other files in the folder on the right (TrackList).
Item {
    id: face
    required property var win
    readonly property alias front: front
    readonly property alias list: list
    readonly property bool library: false
    function key(k, mods) {
        if ((mods & Qt.ControlModifier) && k === Qt.Key_F && !win.home && face.wide) list.search();
        else if (win.home && (k === Qt.Key_Return || k === Qt.Key_Enter)) front.openFeatured();
        else return false;
        return true;
    }
    // responsive: the folder list goes first, then the cover moves above the title, then it goes
    readonly property bool wide: width >= 900
    readonly property bool stacked: width < 600
    readonly property bool showCover: stacked ? height >= 480 && width >= 220 : height >= 300
    readonly property int margin: win.compact ? 16 : stacked ? 24 : 50

    Home { id: front; win: face.win; anchors.fill: parent; visible: win.home }

    // ── the player ──────────────────────────────────────────────────────────
    Item {
        id: playerPage
        anchors.fill: parent
        visible: !win.home
        Backdrop { anchors.fill: parent; source: win.cover; shade: 0.3; empty: Theme.violet }

        // ── the cover and the player ────────────────────────────────────────────
        Item {
            id: body
            x: face.margin
            y: head.height + (face.height < 420 ? 10 : face.stacked ? 18 : 36)
            width: (face.wide ? list.x - 40 : face.width - face.margin) - x
            height: face.height - y - (face.height < 420 ? 8 : face.stacked ? 18 : 40)

            Cover {
                id: art
                visible: face.showCover
                source: win.cover
                failed: !!win.cur && win.failed === win.cur.path
                readonly property real side: face.stacked ? Math.min(body.width, body.height - info.implicitHeight - 24, 320)
                                                         : Math.min(body.height, (body.width - 24) * 0.45, 380)
                width: Math.max(0, side); height: width
                x: face.stacked ? (body.width - width) / 2 : 0
                y: face.stacked ? 0 : (body.height - height) / 2
            }
            Player {
                id: info
                win: face.win
                player: face.win.player
                out: face.win.out
                x: face.stacked || !art.visible ? 0 : art.width + 40
                width: body.width - x
                y: face.stacked ? (art.visible ? art.height + 24 : Math.max(0, (body.height - implicitHeight) / 2))
                               : Math.max(0, (body.height - implicitHeight) / 2)
            }
        }

        // ── right: the folder's other sound files ───────────────────────────────
        TrackList {
            id: list
            win: face.win
            visible: face.wide
            width: Math.min(380, face.width * 0.3)
            x: face.width - width - 40
            y: head.height + 36
            height: face.height - y - 40
        }
    }

    Header {
        id: head
        width: parent.width
        win: face.win; title: qsTr("Player").toUpperCase()
        trail: win.home ? "▸  " + qsTr("Home").toUpperCase() : win.dir ? Format.trail(win.dir, win.homeDir) : ""
        count: !win.home && win.items.length > 1 ? (win.index + 1) + " / " + win.items.length : ""
        back: win.fromHome && !win.home
        onBackClicked: win.home = true
        onCloseClicked: Qt.quit()
    }
}
