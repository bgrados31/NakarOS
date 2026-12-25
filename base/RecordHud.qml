// Floating controls while recording the screen with `nakar record`. 0 % CPU when not recording.
// They are not in the video: `hide_controls` in `rust/recorder` knows them by their place and height, 64 and 47 (those of a theme, by `captureApi.controls`).
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Nacre

PanelWindow {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi
    readonly property var c: nakar.theme.colors

    function clock(seg) {
        const m = Math.floor(seg / 60), s = seg % 60
        return (m < 10 ? "0" : "") + m + ":" + (s < 10 ? "0" : "") + s
    }

    visible: cap.recording && !cap.drawn            // a theme can draw it
    color: "transparent"
    anchors { top: true; right: true }
    margins { top: 64; right: 16 }
    implicitWidth: pill.implicitWidth
    implicitHeight: 47
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    exclusionMode: ExclusionMode.Ignore

    Rectangle {
        id: pill
        implicitWidth: row.implicitWidth + 24
        height: 47; radius: 23.5
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1.5; color: "#e5484d" }

        Row {
            id: row
            anchors.centerIn: parent; spacing: 12
            Rectangle {
                width: 11; height: 11; radius: 6; anchors.verticalCenter: parent.verticalCenter
                color: "#e5484d"
                opacity: root.cap.recordPaused ? 0.25 : root.cap.recordSeconds % 2 === 0 ? 1 : 0.45
                Behavior on opacity { NumberAnimation { duration: 280 } }
            }
            Say { anchors.verticalCenter: parent.verticalCenter; strong: 680; size: 14; color: root.cap.recordPaused ? root.c.muted : root.c.text; text: root.clock(root.cap.recordSeconds) }
            VIcon { visible: root.cap.recordAudio; anchors.verticalCenter: parent.verticalCenter; size: 16; name: "speaker"; color: root.c.muted }
            VIcon { visible: root.cap.recordMic && root.cap.micReady; anchors.verticalCenter: parent.verticalCenter; size: 16; name: "mic"; color: root.c.muted }
            RoundButton {
                size: 32; soft: true
                icon: root.cap.recordPaused ? "play" : "pause"; label: root.cap.recordPaused ? qsTr("Resume") : qsTr("Pause")
                enabled: root.cap.recordPath !== ""
                onClicked: root.cap.pauseRecording()
            }
            RoundButton {
                size: 32; filled: true; danger: true; label: qsTr("Stop")
                onClicked: root.cap.stopRecording()
            }
        }
    }
}
