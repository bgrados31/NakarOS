import QtQuick
import Nakar.Parts
import QtMultimedia

// Title block and transport: the name with its violet tier mark (as Galería's), artist · album,
// the seek bar with the times at its ends (cream fill and a diamond, like the levels), then
// shuffle · repeat · previous · the big play diamond · next · show in Colección · edit tags, and the volume.
Column {
    id: root
    required property var win
    required property var player
    required property var out
    spacing: 0
    readonly property bool small: width < 300
    // a low window: one title line, no file line or hint, tighter gaps; the controls always stay
    readonly property bool low: win.height < 420
    readonly property bool failed: !!win.cur && win.failed === win.cur.path
    readonly property real pos: win.pos

    // ── title ───────────────────────────────────────────────────────────────
    Item {
        width: root.width; height: title.height
        TierMark { id: mark; visible: !root.small; y: 9 }
        Title {
            id: title
            x: mark.visible ? 39 : 0; width: parent.width - x
            maximumLineCount: root.low ? 1 : 2; wrapMode: Text.Wrap; elide: Text.ElideRight
            lineHeight: 0.9
            text: win.cur ? win.shownTitle.toUpperCase() : qsTr("No audio").toUpperCase()
            size: root.small ? 34 : 48
        }
    }
    Text {
        width: root.width; elide: Text.ElideRight
        visible: text !== "" && win.height >= 280
        topPadding: 2
        text: [win.tagArtist, win.tagAlbum].filter(t => t).join("  ·  ")
        color: Theme.cream; font.family: Theme.ui; font.pixelSize: 16; font.weight: Font.DemiBold
    }
    Text {
        visible: !root.low || root.failed
        width: root.width; elide: Text.ElideRight
        topPadding: 6
        text: root.failed ? qsTr("Can't play this file").toUpperCase()
            : !win.cur ? (win.dir ? qsTr("No audio files in this folder").toUpperCase() : qsTr("Open an audio file from Files").toUpperCase())
            : [qsTr("AUDIO").toUpperCase(), Format.ext(win.cur.path).toUpperCase(), win.cur.size >= 0 ? Format.human(win.cur.size) : ""].filter(t => t).join("  ·  ")
        color: root.failed ? Theme.red : Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 0.5
    }
    Item { width: 1; height: root.low ? 10 : root.small ? 18 : 30 }

    // ── seek bar ────────────────────────────────────────────────────────────
    Item {
        width: root.width; height: 22
        opacity: player.seekable && !root.failed ? 1 : 0.4
        Text {
            id: tNow
            anchors.left: parent.left; anchors.verticalCenter: parent.verticalCenter
            width: 46
            text: root.failed ? "0:00" : Format.clock(root.pos); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
        }
        SeekBar {
            anchors.left: tNow.right; anchors.right: tEnd.left; anchors.leftMargin: 6; anchors.rightMargin: 12
            height: parent.height
            handle: true
            enabled: player.seekable
            value: player.duration > 0 ? root.pos / player.duration : 0
            onMoved: v => { if (player.seekable && player.duration > 0) player.position = v * player.duration; }
        }
        Text {
            id: tEnd
            anchors.right: speedBox.visible ? speedBox.left : parent.right; anchors.rightMargin: speedBox.visible ? 12 : 0
            anchors.verticalCenter: parent.verticalCenter
            text: player.duration > 0 && !root.failed ? Format.clock(player.duration) : "–:––"
            color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.DemiBold
        }
        // the speed, after the length (it goes in a very narrow window; ] [ = still work)
        Speed {
            id: speedBox
            win: root.win
            hintTo: transport
            height: 22
            anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
            visible: root.width >= 220
        }
    }
    Item { width: 1; height: root.low ? 6 : root.small ? 14 : 22 }

    // ── transport ───────────────────────────────────────────────────────────
    Item {
        width: root.width; height: 64
        Row {
            id: transport
            property string hint: ""
            anchors.verticalCenter: parent.verticalCenter
            // narrower than the buttons: the row shrinks (play stays whole)
            scale: Math.min(1, root.width / implicitWidth); transformOrigin: Item.Left
            spacing: root.small ? 4 : 10
            Diamond {
                hintTo: transport
                icon: "shuffle"; size: 34
                on: win.shuffle
                tip: win.shuffle ? qsTr("Shuffle: on  ·  S").toUpperCase() : qsTr("Shuffle: off  ·  S").toUpperCase()
                onClicked: win.setShuffle(!win.shuffle)
            }
            Diamond {
                hintTo: transport
                icon: "repeat"; size: 34
                on: win.repeat > 0
                badge: win.repeat === 2 ? "1" : ""
                tip: [qsTr("Repeat: off  ·  R").toUpperCase(), qsTr("Repeat: all  ·  R").toUpperCase(), qsTr("Repeat: one  ·  R").toUpperCase()][win.repeat]
                onClicked: win.repeat = (win.repeat + 1) % 3
            }
            Diamond { hintTo: transport; icon: "prev"; size: 40; enabled: win.items.length > 1 || root.pos > 3000; tip: qsTr("Previous  ·  PgUp").toUpperCase()
                // as players do: back to the start first, the previous file within the first 3 s
                onClicked: { if (player.position > 3000) player.position = 0; else win.go(-1); } }
            Diamond {
                hintTo: transport
                icon: win.playing ? "pause" : "play"; size: 58; big: true
                enabled: !!win.cur && !root.failed
                tip: win.playing ? qsTr("Pause  ·  Space").toUpperCase() : qsTr("Play  ·  Space").toUpperCase()
                onClicked: win.toggle()
            }
            Diamond { hintTo: transport; icon: "next"; size: 40; enabled: win.items.length > 1; tip: qsTr("Next  ·  PgDn").toUpperCase(); onClicked: win.go(1) }
            Diamond { hintTo: transport; visible: !root.small; icon: "folder"; size: 34; enabled: !!win.cur; tip: qsTr("Show in Files").toUpperCase(); onClicked: win.reveal() }
            Diamond { hintTo: transport; visible: !root.small; icon: "pencil"; size: 34; enabled: !!win.cur && !root.failed; tip: qsTr("Edit tags  ·  E").toUpperCase(); onClicked: win.editTags() }
        }
        Volume {
            visible: root.width - transport.width * transport.scale >= 50
            anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
            out: root.out
            overlay: root.win.contentItem
            onChanged: v => root.win.setVolume(v)
        }
    }
    // what the hovered button does, under the row (as Galería's ACCIONES)
    Text {
        visible: !root.low
        width: root.width; height: 14; elide: Text.ElideRight
        text: transport.hint
        color: Theme.creamA(0.7); font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.DemiBold; font.letterSpacing: 1
    }
}
