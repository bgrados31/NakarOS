import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Bottom island: what is playing, always at hand. Click the cover art or name to view it full screen.
Item {
    id: dock
    objectName: "wide"
    required property var win
    property Item behind: null
    property string cover: ""
    property string seed: ""
    property bool shown: true
    signal opened()
    signal queueAsked()
    readonly property bool wide: width >= 760
    readonly property bool roomy: width >= 940
    width: parent.width - 2 * Theme.rim; height: 68
    anchors.horizontalCenter: parent.horizontalCenter
    y: parent.height - (shown ? height + Theme.rim : -8)
    opacity: shown ? 1 : 0; visible: opacity > 0; z: 44
    Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 280; easing.type: Easing.OutCubic } }
    Behavior on opacity { NumberAnimation { duration: 180 } }
    Glass { anchors.fill: parent; behind: dock.behind; radius: 26; tint: Theme.dark ? 0.72 : 0.7 }
    MouseArea { anchors.fill: parent; onWheel: w => dock.win.setVolume(dock.win.out.volume + (w.angleDelta.y > 0 ? 0.05 : -0.05)) }
    RoundImage {
        id: art
        x: 10; y: 10; width: 48; height: 48; radius: 14; pixels: 128
        source: dock.cover; seed: dock.seed; icon: "music"; zoom: open.containsMouse ? 1.06 : 1
    }
    readonly property real side: wide ? Math.max(180, width * 0.27) : 0
    Column {
        id: words
        anchors.left: art.right; anchors.leftMargin: 12; anchors.verticalCenter: parent.verticalCenter
        width: dock.wide ? dock.side - 82 : dock.width - keys.width - x - 22; spacing: 1
        Say { width: parent.width; strong: 660; text: dock.win.shownTitle }
        Say { visible: text !== ""; width: parent.width; quiet: true; size: 12.5; text: dock.win.failed === dock.win.curPath && dock.win.failed ? qsTr("Can't play") : dock.win.tagArtist || (dock.win.cur ? dock.win.cur.artist || "" : "") }
    }
    MouseArea { id: open; x: 6; y: 6; width: words.x + words.width - 6; height: parent.height - 12; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: dock.opened() }
    RoundButton { id: like; readonly property bool fav: dock.win.isFav(dock.win.curPath); visible: dock.wide; x: words.x + words.width + 2; anchors.verticalCenter: parent.verticalCenter; icon: fav ? "heartFill" : "heart"; ink: fav ? Theme.accentText : Theme.cream; tip: qsTr("Favorite  ·  D"); onClicked: dock.win.toggleFav() }
    Transport { id: keys; win: dock.win; x: dock.wide ? like.x + like.width + 8 : dock.width - width - 12; anchors.verticalCenter: parent.verticalCenter; big: 42 }
    Item {
        visible: dock.wide
        anchors.left: keys.right; anchors.leftMargin: 14; anchors.right: extra.left; anchors.rightMargin: 12; height: parent.height
        Say { id: a; anchors.verticalCenter: parent.verticalCenter; size: 12; quiet: true; width: 40; horizontalAlignment: Text.AlignRight; text: Format.clock(dock.win.pos) }
        Vessel { anchors.left: a.right; anchors.right: b.left; anchors.margins: 10; anchors.verticalCenter: parent.verticalCenter; live: false; enabled: dock.win.player.seekable; value: dock.win.player.duration > 0 ? dock.win.pos / dock.win.player.duration : 0; step: 0.02; onMoved: v => dock.win.player.position = v * dock.win.player.duration }
        Say { id: b; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; size: 12; quiet: true; width: 40; text: dock.win.player.duration > 0 ? Format.clock(dock.win.player.duration) : "" }
    }
    Row {
        id: extra
        visible: dock.wide
        anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 2
        Sound { win: dock.win; room: dock.roomy ? 84 : 0 }
        RoundButton { anchors.verticalCenter: parent.verticalCenter; icon: "playlist"; tip: qsTr("Up next"); onClicked: dock.queueAsked() }
    }
    // narrow: progress along the bottom edge
    Rectangle { visible: !dock.wide; x: 26; y: parent.height - 5; width: parent.width - 52; height: 3; radius: 1.5; color: Theme.creamA(0.12)
        Rectangle { height: 3; radius: 1.5; color: Theme.red; width: parent.width * (dock.win.player.duration > 0 ? dock.win.pos / dock.win.player.duration : 0) } }
}
