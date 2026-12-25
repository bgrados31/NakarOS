import QtQuick
import Nakar.Parts

// The speaker: a click mutes, the wheel moves it 5 %, and resting on it opens the volume standing beside it, above everything (`overlay`).
Item {
    id: root
    required property var app
    required property Item overlay
    readonly property var sound: app.audioSettings
    readonly property real level: held >= 0 ? held : sound.muted ? 0 : sound.volume || 0
    readonly property string words: Math.round(level * 100) + " %" // untranslated
    property real held: -1
    property bool open: false
    readonly property bool hot: tab.containsMouse || pop.containsMouse || pop.pressed
    onHotChanged: if (hot) { open = true; leave.stop(); } else leave.restart()
    Timer { id: leave; interval: 350; onTriggered: root.open = false }
    Timer { id: settle; interval: 500; onTriggered: root.held = -1 }
    property real turned: 0
    function wheel(w) {
        turned += w.angleDelta.y !== 0 ? w.angleDelta.y : w.pixelDelta.y * 4;
        const n = turned > 0 ? Math.floor(turned / 120) : Math.ceil(turned / 120);
        if (n) { turned -= n * 120; app.stepVolume(n * 0.05); }
        w.accepted = true;
    }
    width: 48; height: 46
    Accessible.role: Accessible.Button; Accessible.name: qsTr("Mute · M")
    VIcon { anchors.horizontalCenter: parent.horizontalCenter; y: 4; name: root.level < 0.01 ? "mute" : "speaker"; size: 20; color: root.open ? Theme.teal : Theme.cream }
    Words { anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; text: root.words; color: root.open ? Theme.teal : Theme.muted; font.family: Theme.cond; font.pixelSize: 10; font.weight: Font.Bold }
    MouseArea { id: tab; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.app.toggleMute(); onWheel: w => root.wheel(w) }
    onOpenChanged: if (open) {
        const p = root.mapToItem(overlay, root.width / 2, 0), up = p.y > 120;
        plate.height = Math.min(190, up ? p.y - 6 : overlay.height - p.y - root.height - 6);
        plate.x = Math.max(0, Math.min(overlay.width - plate.width, Math.round(p.x - plate.width / 2)));
        plate.y = Math.round(up ? p.y - plate.height - 2 : p.y + root.height + 2);
    }
    Rectangle {
        id: plate
        parent: root.overlay
        z: 1000; visible: root.open; width: 52; height: 190
        color: Theme.navA(0.98); border.width: 1; border.color: Theme.creamA(0.14)
        Words { anchors.horizontalCenter: parent.horizontalCenter; y: 10; text: root.words; font.family: Theme.cond; font.pixelSize: 12; font.weight: Font.Bold }
        Item {
            id: track
            anchors.horizontalCenter: parent.horizontalCenter; y: 36; width: 22; height: parent.height - 52
            Rectangle { anchors.horizontalCenter: parent.horizontalCenter; width: 4; height: parent.height; color: Theme.creamA(0.16)
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: parent.height * root.level; color: Theme.cream } }
            Rectangle { anchors.horizontalCenter: parent.horizontalCenter; y: track.height * (1 - root.level) - 6; width: 12; height: 12; rotation: 45; color: pop.pressed ? Theme.teal : Theme.cream; border.width: 2; border.color: Theme.nav }
        }
        MouseArea {
            id: pop
            anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: Qt.SizeVerCursor
            function to(y) { settle.stop(); root.held = Math.max(0, Math.min(1, 1 - (y - track.y) / track.height)); root.app.setVolume(root.held); }
            onPressed: m => to(m.y)
            onPositionChanged: m => { if (pressed) to(m.y); }
            onReleased: settle.restart()
            onCanceled: root.held = -1
            onWheel: w => root.wheel(w)
        }
    }
    Component.onDestruction: plate.destroy()
}
