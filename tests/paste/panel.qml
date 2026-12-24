import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    implicitWidth: 100
    implicitHeight: 50
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    TextInput {
        focus: true
        onActiveFocusChanged: if (activeFocus) console.log("PANEL")
    }
}
