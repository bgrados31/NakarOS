import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import "../Menus.js" as Menus

// A track, episode, or station row inside a panel.
Item {
    id: row
    required property var app
    required property var track
    property int index: -1
    property bool showCover: true
    property bool showSource: false
    property bool movable: false
    property int moveCount: 0
    property var menuCtx: ({})
    signal activated()
    signal moved(int from, int to)

    readonly property bool isCurrent: !!(app.currentTrack && track && app.currentTrack.id === track.id)
    readonly property bool liked: track ? (track.kind === "radio" ? app.isRadioSaved(track.id) : app.isLiked(track.id)) : false
    readonly property bool compact: width < 440
    readonly property color lit: Theme.angular ? Theme.teal : Theme.accentText

    width: parent ? parent.width : 400
    height: 58

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 6
        anchors.rightMargin: 6
        radius: Theme.r(14)
        color: row.isCurrent
             ? Theme.fade(row.lit, Theme.dark ? 0.16 : 0.12)
             : hover.containsMouse
             ? Theme.creamA(Theme.dark ? 0.06 : 0.05)
             : "transparent"
    }

    Rectangle { visible: Theme.angular; x: 6; width: 4; height: parent.height; color: row.isCurrent ? Theme.teal : hover.containsMouse ? Theme.red : Theme.creamA(0.15) }

    MouseArea {
        id: hover
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        cursorShape: Qt.PointingHandCursor
        onClicked: m => {
            if (m.button === Qt.RightButton) {
                const pt = row.mapToItem(row.app.contentItem, m.x, m.y);
                row.app.openTrackMenu(row.track, row.menuCtx, null, pt.x, pt.y);
            } else {
                row.activated();
            }
        }
    }

    // ── left: index / playing bars + cover art ──
    Item {
        id: lead
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        width: row.showCover ? (row.compact ? 42 : 70) : 28
        height: 42

        Item {
            visible: !row.showCover || !row.compact
            width: 24
            height: parent.height
            PlayingBars {
                visible: row.isCurrent
                anchors.centerIn: parent
                playing: row.isCurrent && row.app.playing
            }
            Say {
                visible: !row.isCurrent && row.index >= 0
                anchors.centerIn: parent
                size: 13
                quiet: true
                text: String(row.index + 1)
            }
        }

        CoverArt {
            visible: row.showCover
            x: row.compact ? 0 : 28
            width: 42
            height: 42
            radius: Theme.r(10)
            pixels: 120
            app: row.app
            cover: row.track ? (row.track.cover || "") : ""
            seed: row.track ? (row.track.title || "") : ""
            icon: row.track && row.track.kind === "radio" ? "wifi"
                : row.track && row.track.kind === "episode" ? "mic"
                : "music"
        }
    }

    // ── center: title + subtitle ──
    Column {
        anchors.left: lead.right
        anchors.leftMargin: 12
        anchors.right: actions.left
        anchors.rightMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2

        Say {
            width: parent.width
            size: 14
            strong: row.isCurrent ? 680 : 560
            color: row.isCurrent ? row.lit : Theme.cream
            text: row.track ? (row.track.title || "") : ""
        }
        Row {
            width: parent.width
            spacing: 8
            Say {
                width: Math.min(implicitWidth, parent.width - (srcTag.visible ? srcTag.width + 8 : 0))
                size: 12
                quiet: true
                text: {
                    if (!row.track) return "";
                    const parts = [];
                    if (row.track.artist) parts.push(row.track.artist);
                    if (row.track.album && !row.compact) parts.push(row.track.album);
                    return parts.join(" · ");
                }
            }
            Rectangle {
                id: srcTag
                visible: row.showSource && !row.compact && !!(row.track && row.track.source)
                anchors.verticalCenter: parent.verticalCenter
                width: srcLbl.implicitWidth + 10
                height: 18
                radius: Theme.r(9)
                color: Theme.creamA(0.08)
                Say {
                    id: srcLbl
                    anchors.centerIn: parent
                    size: 10
                    quiet: true
                    text: row.track ? Menus.sourceLabel(row.track.source) : ""
                }
            }
        }
    }

    // ── right: reorder (if sortable), duration, like, and menu ──
    Row {
        id: actions
        anchors.right: parent.right
        anchors.rightMargin: 12
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2

        RoundButton {
            visible: row.movable && row.index > 0 && !row.compact
            size: 30
            icon: "up"
            tip: qsTr("Move up")
            onClicked: row.moved(row.index, row.index - 1)
        }
        RoundButton {
            visible: row.movable && row.index >= 0 && row.index + 1 < row.moveCount && !row.compact
            size: 30
            icon: "chev"
            tip: qsTr("Move down")
            onClicked: row.moved(row.index, row.index + 1)
        }
        Say {
            visible: !row.compact && (!!(row.track && row.track.live) || (row.track && row.track.dur > 0))
            anchors.verticalCenter: parent.verticalCenter
            width: 52
            horizontalAlignment: Text.AlignRight
            size: 12
            quiet: true
            text: row.track && row.track.live ? qsTr("Live")
                : row.track && row.track.dur > 0 ? Format.clock(row.track.dur)
                : ""
        }
        RoundButton {
            size: 34
            icon: row.liked ? "heartFill" : "heart"
            ink: row.liked ? row.lit : Theme.muted
            tip: row.track && row.track.kind === "radio"
               ? (row.liked ? qsTr("Remove station") : qsTr("Save station"))
               : (row.liked ? qsTr("Unlike") : qsTr("Like"))
            onClicked: {
                if (!row.track) return;
                if (row.track.kind === "radio") row.app.toggleSaveRadio(row.track);
                else row.app.toggleLike(row.track);
            }
        }
        RoundButton {
            id: moreBtn
            size: 34
            icon: "more"
            tip: qsTr("More options")
            onClicked: row.app.openTrackMenu(row.track, row.menuCtx, moreBtn, 0, 0)
        }
    }
}
