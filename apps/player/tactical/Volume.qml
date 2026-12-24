import QtQuick
import Nakar.Parts

// The speaker, as in Music: a click mutes, the wheel steps 5 %, and hovering it shows the
// volume as a vertical slider above it (the plate hangs from `overlay` so nothing clips it).
Item {
    id: root
    required property var out       // the AudioOutput
    required property Item overlay
    width: 44; height: 46
    property bool open: false
    readonly property bool hot: btn.containsMouse || pop.containsMouse || pop.pressed
    onHotChanged: if (hot) { open = true; closeTimer.stop(); } else closeTimer.restart()
    Timer { id: closeTimer; interval: 350; onTriggered: root.open = false }
    readonly property int shown: out.muted ? 0 : Math.round(out.volume * 100)
    signal changed(real v)

    property real wheelAcc: 0
    function wheel(w) {
        wheelAcc += w.angleDelta.y !== 0 ? w.angleDelta.y : w.pixelDelta.y * 4;
        const steps = wheelAcc > 0 ? Math.floor(wheelAcc / 120) : Math.ceil(wheelAcc / 120);
        if (steps !== 0) { wheelAcc -= steps * 120; changed(out.volume + steps * 0.05); }
        w.accepted = true;
    }

    VIcon { anchors.horizontalCenter: parent.horizontalCenter; y: 4; name: root.shown === 0 ? "mute" : "speaker"; size: 20; color: out.muted ? Theme.red : root.open ? Theme.teal : btn.containsMouse ? Theme.white : Theme.cream }
    Text { anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; text: root.shown + " %"; color: root.open ? Theme.teal : Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold }
    MouseArea {
        id: btn; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
        onClicked: out.muted = !out.muted
        onWheel: w => root.wheel(w)
    }

    function place() {
        const p = root.mapToItem(overlay, root.width / 2, 0);
        plate.x = Math.max(0, Math.min(overlay.width - plate.width, Math.round(p.x - plate.width / 2)));
        plate.height = Math.min(190, Math.max(110, p.y - 4));   // a short window: a shorter plate
        plate.y = Math.max(0, Math.round(p.y - plate.height - 2));
    }
    onOpenChanged: if (open) place()
    Rectangle {
        id: plate
        parent: root.overlay
        z: 1000
        visible: root.open
        width: 52; height: 190
        color: Theme.navA(0.98); radius: Theme.radius
        border.width: 1; border.color: Theme.creamA(0.14)
        Text { anchors.horizontalCenter: parent.horizontalCenter; y: 10; text: root.shown + " %"; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold }
        Item {
            id: track
            anchors.horizontalCenter: parent.horizontalCenter
            y: 36; width: 22; height: parent.height - 52
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter; width: 4; height: parent.height; color: Theme.creamA(0.16)
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: parent.height * root.shown / 100; color: Theme.cream }
            }
            Rectangle { anchors.horizontalCenter: parent.horizontalCenter; y: track.height * (1 - root.shown / 100) - 6; width: 12; height: 12; rotation: Theme.angular ? 45 : 0; radius: Theme.angular ? 0 : 6; color: pop.pressed ? Theme.teal : Theme.cream; border.width: 2; border.color: Theme.nav }
        }
        // the whole plate takes the pointer: press or drag up and down anywhere on it
        MouseArea {
            id: pop
            anchors.fill: parent
            hoverEnabled: true; preventStealing: true
            cursorShape: Qt.SizeVerCursor
            function at(y) { return 1 - (y - track.y) / track.height; }
            onPressed: m => root.changed(at(m.y))
            onPositionChanged: m => { if (pressed) root.changed(at(m.y)); }
            onWheel: w => root.wheel(w)
        }
    }
}
