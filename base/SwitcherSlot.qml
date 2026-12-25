// Quick window switcher (Alt+Tab). Receives keyboard input while open;
// checks the real Alt state in the compositor so it does not stay stuck open on quick taps (<40 ms).
import QtQuick
import Quickshell
import Quickshell.Wayland
import org.kde.plasma.private.keyboardindicator as KeyboardIndicator

PanelWindow {
    id: root
    required property var nakar
    visible: nakar.switcherOpen
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Ignore

    KeyboardIndicator.KeyState {
        id: altState
        key: Qt.Key_Alt
        onPressedChanged: {
            if (!pressed && root.visible && root.nakar.switcherFromAlt) {
                altCheckTimer.stop()
                root.nakar.commitSwitcher()
            }
        }
    }

    // If Alt was already released before the window got focus, confirm immediately instead of staying open
    Timer {
        id: altCheckTimer
        interval: 35
        onTriggered: {
            if (root.visible && root.nakar.switcherFromAlt && !altState.pressed) {
                root.nakar.commitSwitcher()
            }
        }
    }

    onVisibleChanged: {
        if (visible) {
            keyBox.forceActiveFocus()
            if (root.nakar.switcherFromAlt) {
                if (!altState.pressed) altCheckTimer.restart()
            }
        } else {
            altCheckTimer.stop()
        }
    }

    Item {
        id: keyBox
        anchors.fill: parent
        focus: true
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Tab) {
                root.nakar.stepSwitcher(e.modifiers & Qt.ShiftModifier ? -1 : 1)
                e.accepted = true
            } else if (e.key === Qt.Key_Backtab) {
                root.nakar.stepSwitcher(-1)
                e.accepted = true
            } else if (e.key === Qt.Key_Right || e.key === Qt.Key_Left) {
                root.nakar.stepSwitcher(e.key === Qt.Key_Right ? 1 : -1)
                e.accepted = true
            } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Up) {
                root.nakar.leapSwitcher(e.key === Qt.Key_Down ? 1 : -1)
                e.accepted = true
            } else if (e.key >= Qt.Key_1 && e.key <= Qt.Key_9) {       // its number goes straight to it
                const n = e.key - Qt.Key_1
                if (n < root.nakar.switcherList.length) { root.nakar.switcherIndex = n; root.nakar.commitSwitcher() }
                e.accepted = true
            } else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                root.nakar.commitSwitcher()
                e.accepted = true
            } else if (e.key === Qt.Key_Escape) {
                root.nakar.cancelSwitcher()
                e.accepted = true
            } else if (e.key === Qt.Key_Delete || e.key === Qt.Key_W) {
                const it = root.nakar.switcherList[root.nakar.switcherIndex]
                if (it) root.nakar.closeSwitcherItem(it.uuid)
                e.accepted = true
            }
        }
        Keys.onReleased: e => {
            if (e.key === Qt.Key_Alt) {
                altCheckTimer.stop()
                root.nakar.commitSwitcher()
                e.accepted = true
            }
        }
        MouseArea { anchors.fill: parent; onClicked: root.nakar.cancelSwitcher() }
        View { anchors.fill: parent; slot: "switcher"; nakar: root.nakar; active: root.visible }
    }
}
