import QtQuick
import Nakar.Parts
import ".."

// A song as one more match of a history: its strip, number, cover, title and artist, album and how long it lasts. The one playing, in teal.
// Under the pointer come its star and its menu; in a list that can be ordered, the grip in place of the number.
Item {
    id: row
    required property var app
    required property var track
    property int num: 0
    property bool current: false
    property bool compact: false
    property bool movable: false
    property bool removable: false
    property bool held: false
    property var ctx: ({})
    signal activated()
    signal removed()
    signal grabbed()
    signal dragged(real y)               // in window coordinates
    signal dropped()
    readonly property bool hot: hover.hovered || held
    readonly property bool radio: track.kind === "radio"
    readonly property bool liked: radio ? app.isRadioSaved(track.id) : app.isLiked(track.id)
    readonly property bool bare: width < 300              // the cover goes before the title does
    readonly property bool album: !compact && width >= 560
    height: compact ? 52 : 62
    HoverHandler { id: hover }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: row.current ? Theme.fade(Theme.teal, 0.16) : Theme.lineA(row.hot ? 0.09 : 0.04) }
            GradientStop { position: 1; color: row.current ? Theme.fade(Theme.teal, 0.03) : Theme.lineA(row.hot ? 0.05 : 0.02) }
        }
    }
    Rectangle { width: 4; height: parent.height; color: row.current ? Theme.teal : row.hot ? Theme.red : Theme.creamA(0.15) }
    MouseArea {
        anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: m => { if (m.button === Qt.RightButton) { const p = mapToItem(null, m.x, m.y); row.app.openTrackMenu(row.track, row.ctx, null, p.x, p.y); } else row.activated(); }
    }
    Words {
        visible: !row.current && !(row.movable && row.hot)
        x: 10; width: 34; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 1; horizontalAlignment: Text.AlignHCenter
        big: true; text: row.num; color: Theme.muted; font.pixelSize: row.compact ? 18 : 22
    }
    VIcon { visible: row.current && !(row.movable && row.hot); x: 27 - width / 2; anchors.verticalCenter: parent.verticalCenter; name: "play"; size: 13; color: Theme.teal }
    Item {
        visible: row.movable && row.hot
        x: 9; width: 36; height: parent.height
        Column { anchors.centerIn: parent; spacing: 4; Repeater { model: 3; Rectangle { width: 16; height: 2; color: grip.containsMouse || row.held ? Theme.teal : Theme.cream } } }
        MouseArea {
            id: grip
            anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: row.held ? Qt.ClosedHandCursor : Qt.OpenHandCursor
            onPressed: { row.held = true; row.grabbed(); }
            onPositionChanged: m => { if (row.held) row.dragged(mapToItem(null, m.x, m.y).y); }
            onReleased: { row.held = false; row.dropped(); }
            onCanceled: { row.held = false; row.dropped(); }
        }
    }
    CoverArt {
        visible: !row.bare
        x: 54; anchors.verticalCenter: parent.verticalCenter; width: row.height - 14; height: width
        app: row.app; pixels: 120; cover: row.track.cover || ""; seed: row.track.title || ""
        icon: row.radio ? "wifi" : row.track.kind === "episode" ? "mic" : "music"
        Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.15) }
    }
    Column {
        x: row.bare ? 52 : 54 + row.height; anchors.verticalCenter: parent.verticalCenter
        width: (row.album ? row.width * 0.56 : row.width - (row.hot ? tools.width + 16 : 70)) - x
        Words { width: parent.width; text: row.track.title || ""; color: row.current ? Theme.teal : Theme.cream; font.pixelSize: row.compact ? 13 : 15; font.weight: Font.DemiBold }
        Words { width: parent.width; text: row.track.artist || ""; color: Theme.muted; font.pixelSize: 12 }
    }
    Words {
        visible: row.album
        x: row.width * 0.58; width: row.width - x - 130; anchors.verticalCenter: parent.verticalCenter
        text: (row.track.album || "").toUpperCase(); color: Theme.muted; font.pixelSize: 12; font.weight: Font.DemiBold; font.letterSpacing: 1
    }
    VIcon { visible: row.liked && !row.hot && !row.compact; anchors.right: parent.right; anchors.rightMargin: 84; anchors.verticalCenter: parent.verticalCenter; name: "star"; size: 14; color: Theme.gold }
    Words {
        visible: !row.hot
        anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 1
        big: !row.track.live; text: row.track.live ? qsTr("Live") : row.track.dur > 0 ? Format.clock(row.track.dur) : ""
        color: row.current ? Theme.teal : Theme.cream; font.pixelSize: row.track.live ? 12 : row.compact ? 18 : 22
    }
    Row {
        id: tools
        visible: row.hot && !row.held
        anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
        BarButton { icon: row.liked ? "star" : "starLine"; tip: row.radio ? (row.liked ? qsTr("Remove station") : qsTr("Save station")) : row.liked ? qsTr("Unlike") : qsTr("Like"); onActivated: row.radio ? row.app.toggleSaveRadio(row.track) : row.app.toggleLike(row.track) }
        BarButton { id: more; icon: "more"; tip: qsTr("More options"); onActivated: row.app.openTrackMenu(row.track, row.ctx, more, 0, 0) }
        BarButton { visible: row.removable; icon: "close"; danger: true; tip: row.ctx.playlistId ? qsTr("Remove from playlist") : qsTr("Remove from queue"); onActivated: row.removed() }
    }
}
