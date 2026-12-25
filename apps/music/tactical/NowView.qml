import QtQuick
import QtQuick.Effects
import Nakar.Parts
import ".."
import "../Menus.js" as Menus

// The open player: the cover, blurred, fills the window; the cover itself with red blades at its corners, the song and its controls under it, and
// the lyrics, the queue or the chapters on dark glass at the right. In narrow windows the glass takes the place of the cover.
Item {
    id: view
    required property var app
    readonly property var song: app.currentTrack
    readonly property var st: app.state
    readonly property bool slim: width < 900
    readonly property int m: width < 700 ? 16 : 28
    readonly property string panel: app.nowPanel
    readonly property bool open: panel !== ""
    readonly property string cover: app.currentCoverUrl || (song ? song.cover || "" : "")
    opacity: 0
    Component.onCompleted: opacity = 1
    Behavior on opacity { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
    MouseArea { anchors.fill: parent; onPressed: view.app.startSystemMove(); onDoubleClicked: view.app.toggleFull(); onWheel: w => w.accepted = true }

    Rectangle { anchors.fill: parent; color: Theme.nav }
    // painted once per song, a quarter of its size: the player's clock does not blur it again
    Item {
        visible: !Theme.plain
        width: Math.ceil(view.width / 4); height: Math.ceil(view.height / 4); scale: 4; transformOrigin: Item.TopLeft; opacity: 0.85
        layer.enabled: true; layer.smooth: true
        CoverArt { id: far; visible: false; app: view.app; cover: view.cover }
        Image { id: soft; anchors.fill: parent; visible: false; source: far.resolved; sourceSize.width: 240; fillMode: Image.PreserveAspectCrop; asynchronous: true }
        MultiEffect { anchors.fill: parent; source: soft; blurEnabled: true; blur: 1; blurMax: 32; autoPaddingEnabled: false }
    }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Theme.navA(0.55) }
            GradientStop { position: 0.6; color: Theme.navA(0.35) }
            GradientStop { position: 1; color: Theme.navA(0.6) }
        }
    }
    Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0.6; color: Theme.navA(0) } GradientStop { position: 1; color: Theme.navA(0.7) } } }

    Row {
        x: view.m; y: 18; spacing: 8
        CtlButton { width: 40; height: 40; icon: "chev"; tip: qsTr("Back"); onClicked: view.app.nowPlaying = false }
        Column {
            anchors.verticalCenter: parent.verticalCenter; width: Math.max(0, toggles.x - x - view.m - 16)
            Words { width: parent.width; text: qsTr("Playing from").toUpperCase(); color: Theme.creamA(0.6); font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 2 }
            Words { width: parent.width; big: true; text: (view.app.queue.sourceName || qsTr("Your music")).toUpperCase(); font.pixelSize: 22 }
        }
    }
    component Toggle: Item {
        id: t
        property string text: ""
        property string icon: ""
        property bool corners: false
        property bool on: false
        property string tip: ""
        signal clicked()
        width: text ? word.implicitWidth + 30 : 36; height: 36
        Rectangle { anchors.fill: parent; color: t.on ? Theme.creamA(0.9) : Theme.lineA(over.containsMouse ? 0.18 : 0.08); border.width: 1; border.color: Theme.lineA(0.25) }
        Words { id: word; visible: t.text !== ""; anchors.centerIn: parent; text: t.text.toUpperCase(); color: t.on ? Theme.nav : Theme.cream; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1.5 }
        VIcon { visible: t.icon !== ""; anchors.centerIn: parent; name: t.icon || "mark"; size: 16; color: t.on ? Theme.nav : Theme.cream }
        CornerMark { visible: t.corners; anchors.centerIn: parent; size: 16 }
        Accessible.role: Accessible.Button; Accessible.name: tip || text
        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: t.clicked() }
        Tip { shown: over.containsMouse; text: t.tip }
    }
    Row {
        id: toggles
        readonly property bool full: view.app.visibility === Window.FullScreen
        readonly property real speed: view.app.audioSettings.rate || 1
        anchors.right: parent.right; anchors.rightMargin: view.m; y: 22; spacing: view.width < 700 ? 6 : 10
        VolumeKnob { app: view.app; overlay: view; y: -4 }
        Toggle { text: view.app.rateText(parent.speed); on: Math.abs(parent.speed - 1) > 0.02; tip: qsTr("Speed · [ and ]"); onClicked: view.app.setRate(parent.speed >= 1.99 ? 0.75 : parent.speed + 0.25) }
        Toggle { icon: "sliders"; on: !!(view.app.audioSettings.eqEnabled || (view.app.audioSettings.crossfadeMs || 0) > 0); tip: qsTr("Sound & equalizer"); onClicked: view.app.openAudioDialog() }
        Toggle { text: view.open ? qsTr("Cover") : qsTr("Lyrics"); onClicked: view.app.nowPanel = view.open ? "" : "lyrics" }
        Toggle { readonly property bool small: view.width < 1000; text: small ? "" : parent.full ? qsTr("Exit full screen") : qsTr("Full screen"); corners: small; tip: small ? qsTr("Full screen") : ""; onClicked: view.app.toggleFull() }
    }

    Item {
        id: stage
        readonly property bool bare: view.slim && view.open
        readonly property real side: bare ? 0 : Math.max(0, Math.min(width - 24, height - deck.height - 30))
        anchors { top: parent.top; bottom: parent.bottom; topMargin: 80; bottomMargin: view.slim ? 20 : 40 }
        x: view.slim ? view.m : view.open ? parent.width * 0.06 : (parent.width - width) / 2
        width: view.slim ? parent.width - 2 * view.m : view.open ? parent.width * 0.4 : Math.min(parent.width * 0.5, 620)
        Behavior on x { enabled: view.opacity === 1; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        Behavior on width { enabled: view.opacity === 1; NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        Item {
            id: art
            visible: stage.side >= 60; anchors.horizontalCenter: parent.horizontalCenter; width: stage.side; height: width
            Rectangle { anchors.fill: parent; anchors.margins: -10; color: Qt.rgba(0, 0, 0, 0.25) }
            CoverArt { anchors.fill: parent; app: view.app; pixels: 900; cover: view.cover; seed: view.song ? view.song.title || "" : ""; icon: view.song && view.song.kind === "radio" ? "wifi" : view.song && view.song.kind === "episode" ? "mic" : "music" }
            Rectangle { anchors.fill: parent; color: "transparent"; border.width: 2; border.color: Theme.creamA(0.7) }
            Repeater {
                model: 4
                Item {
                    required property int index
                    x: index === 1 || index === 2 ? art.width - 18 : -12; y: index > 1 ? art.height - 18 : -12; width: 30; height: 30; rotation: index * 90
                    Rectangle { width: 30; height: 6; color: Theme.red }
                    Rectangle { width: 6; height: 30; color: Theme.red }
                }
            }
        }
        Column {
            id: deck
            readonly property int side: view.open && !view.slim ? Text.AlignLeft : Text.AlignHCenter
            y: art.visible ? art.height + 26 : stage.height - height; width: parent.width; spacing: 2
            Item {
                width: parent.width; height: name.height
                Words { id: name; x: deck.side === Text.AlignLeft ? 0 : 40; width: parent.width - x - 40; horizontalAlignment: deck.side; big: true; text: (!view.song ? qsTr("Nothing playing") : view.st.live && view.st.liveTitle ? view.st.liveTitle : view.song.title || "").toUpperCase(); font.pixelSize: view.slim || view.height < 620 ? 36 : 52 }
                CtlButton { readonly property bool liked: !!view.song && view.app.isLiked(view.song.id); visible: !!view.song; anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; icon: liked ? "star" : "starLine"; ink: liked ? Theme.gold : Theme.cream; tip: qsTr("Like · D"); onClicked: view.app.toggleLikeCurrent() }
            }
            Item {
                width: parent.width; height: who.height
                Row {
                    id: credits
                    x: deck.side === Text.AlignLeft ? 0 : (parent.width - width) / 2; spacing: 10
                    Words { id: who; width: Math.min(implicitWidth, deck.width * (disc.visible ? 0.6 : 1)); text: (view.song ? view.song.artist || Menus.sourceLabel(view.song.source) : "").toUpperCase(); color: one.containsMouse ? Theme.white : Theme.gold; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: 1.5
                        MouseArea { id: one; anchors.fill: parent; enabled: !!(view.song && view.song.artist && view.song.kind !== "radio"); hoverEnabled: true; cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: view.app.openCollection("artist", { id: view.song.artistId || "", source: view.song.source || "local", title: view.song.artist }) } }
                    Words { id: disc; visible: !!(view.song && view.song.album && view.song.kind !== "radio"); width: Math.min(implicitWidth, deck.width * 0.36); anchors.baseline: who.baseline; text: view.song ? "·  " + (view.song.album || "").toUpperCase() : ""; color: two.containsMouse ? Theme.white : Theme.creamA(0.55); font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 1.2
                        MouseArea { id: two; anchors.fill: parent; enabled: !!(view.song && view.song.albumId); hoverEnabled: true; cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor; onClicked: view.app.openCollection("album", { id: view.song.albumId, source: view.song.source || "local", title: view.song.album }) } }
                }
            }
            Item { width: 1; height: view.slim ? 6 : 16 }
            Seek { id: seek; app: view.app; bold: true; width: parent.width }
            Item {
                width: parent.width; height: 20
                Words { text: view.st.live ? qsTr("LIVE") : Format.clock(seek.ms); font.pixelSize: 12; font.weight: Font.DemiBold }
                Words { anchors.right: parent.right; text: seek.total > 0 ? Format.clock(seek.total) : ""; color: Theme.creamA(0.6); font.pixelSize: 12; font.weight: Font.DemiBold }
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter; spacing: view.width < 700 ? 18 : 30
                CtlButton { anchors.verticalCenter: parent.verticalCenter; icon: "shuffle"; on: !!view.st.shuffle; tip: qsTr("Shuffle · S"); onClicked: view.app.toggleShuffle() }
                CtlButton { anchors.verticalCenter: parent.verticalCenter; icon: "prev"; enabled: !!view.st.canPrev; tip: qsTr("Previous · P"); onClicked: view.app.prevTrack() }
                PlayDiamond { app: view.app; side: view.height < 520 ? 34 : 46; glyph: side * 0.48 }
                CtlButton { anchors.verticalCenter: parent.verticalCenter; icon: "next"; enabled: !!view.st.canNext; tip: qsTr("Next · N"); onClicked: view.app.nextTrack() }
                CtlButton { anchors.verticalCenter: parent.verticalCenter; icon: "repeat"; on: (view.st.repeat || "off") !== "off"; badge: view.st.repeat === "one" ? "1" : ""; tip: Menus.repeatLabel(view.st.repeat); onClicked: view.app.cycleRepeat() }
            }
        }
    }

    Item {
        id: glass
        visible: view.open && height >= 110
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right; topMargin: 80; bottomMargin: view.slim ? 20 + deck.height + 16 : 40; rightMargin: view.slim ? view.m : parent.width * 0.05 }
        width: view.slim ? parent.width - 2 * view.m : parent.width * 0.42
        Rectangle { anchors.fill: parent; color: Theme.navA(0.6); border.width: 1; border.color: Theme.lineA(0.22) }
        Rectangle { anchors.fill: parent; anchors.margins: 1; gradient: Gradient { GradientStop { position: 0; color: Theme.lineA(0.07) } GradientStop { position: 0.5; color: Theme.lineA(0) } } }
        Rectangle { y: 30; width: 4; height: Math.min(60, parent.height - 40); color: Theme.red }
        Row {
            x: 28; y: 14; spacing: 22
            Repeater {
                model: inside.tabs
                Words {
                    id: tab
                    required property var modelData
                    readonly property bool on: view.panel === modelData.id
                    height: 32; verticalAlignment: Text.AlignVCenter; text: modelData.label.toUpperCase(); color: on ? Theme.cream : over.containsMouse ? Theme.white : Theme.creamA(0.5); font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 3
                    Rectangle { visible: tab.on; anchors.bottom: parent.bottom; width: parent.width - 3; height: 2; color: Theme.red }
                    MouseArea { id: over; anchors.fill: parent; anchors.margins: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: view.app.nowPanel = tab.modelData.id }
                }
            }
        }
        Panels { id: inside; anchors { fill: parent; topMargin: 60; leftMargin: 16; rightMargin: 16; bottomMargin: 16 } app: view.app; shown: view.panel; big: true; size: view.slim ? (view.width < 700 ? 19 : 23) : 28 }
    }
}
