// Capture layers: countdown, full-screen interactive selector, corner thumbnail, and recording pill.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Nacre

Scope {
    id: root
    required property var nakar
    readonly property var cap: nakar.captureApi

    // ── countdown when a delay was requested ──
    PanelWindow {
        visible: root.cap.countdown > 0 && !root.nakar.theme.draws.includes(root.cap.soon ? "recorder" : "shots")      // a theme can draw it, and the thumbnail
        color: "transparent"
        anchors { top: true }
        margins { top: 64 }
        implicitWidth: countBox.implicitWidth
        implicitHeight: 54
        WlrLayershell.layer: WlrLayer.Overlay
        // Waiting for a screenshot the keys stay where they were: the wait is there to open a menu, and it would close
        WlrLayershell.keyboardFocus: root.cap.soon ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
        exclusionMode: ExclusionMode.Ignore

        Rectangle {
            id: countBox
            implicitWidth: countRow.implicitWidth + 28
            height: 50; radius: 25
            color: Qt.alpha(root.nakar.theme.colors.surface, 0.95)
            border { width: 2; color: root.nakar.theme.colors.accent }
            Row {
                id: countRow
                anchors.centerIn: parent; spacing: 12
                Say { anchors.verticalCenter: parent.verticalCenter; title: true; size: 22; text: qsTr("Capturing in %1…").arg(root.cap.countdown) }
                RoundButton { size: 32; soft: true; label: qsTr("Cancel"); onClicked: root.cap.cancel() }
            }
        }
        Shortcut { sequence: "Escape"; enabled: root.cap.countdown > 0; onActivated: root.cap.cancel() }
    }

    // ── full-screen interactive selector over the frozen screen ──
    PanelWindow {
        id: overlay
        screen: root.cap.activeScreenObj()
        visible: root.cap.active
        color: "transparent"
        WlrLayershell.namespace: "on-screen-display"       // KWin opens it at once: growing, the frozen screen would be seen twice
        anchors { top: true; bottom: true; left: true; right: true }
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
        exclusionMode: ExclusionMode.Ignore
        View { anchors.fill: parent; slot: "capture"; nakar: root.nakar; active: overlay.visible }
    }

    CaptureToast { nakar: root.nakar }
    RecordHud { nakar: root.nakar }
}
