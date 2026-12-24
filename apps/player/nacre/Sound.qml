import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Volume: the speaker mutes and the glass slider adjusts it.
Row {
    id: box
    required property var win
    property real room: 84
    spacing: 2
    RoundButton { anchors.verticalCenter: parent.verticalCenter; icon: box.win.out.muted || box.win.out.volume === 0 ? "mute" : "speaker"; tip: qsTr("Mute  ·  M"); onClicked: box.win.out.muted = !box.win.out.muted }
    Vessel { visible: box.room > 0; anchors.verticalCenter: parent.verticalCenter; width: box.room; value: box.win.out.muted ? 0 : box.win.prefs.volume !== undefined ? box.win.out.volume : 0; onMoved: v => box.win.setVolume(v) }
}
