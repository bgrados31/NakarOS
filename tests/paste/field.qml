import QtQuick
import Quickshell

FloatingWindow {
    visible: true
    implicitWidth: 520
    implicitHeight: 220
    TextEdit {
        anchors.fill: parent
        focus: true
        onActiveFocusChanged: if (activeFocus) console.log("FOCUS")
        onTextChanged: console.log("TEXT", JSON.stringify(text))
        Keys.onPressed: event => console.log("PRESSES", event.key, event.modifiers)
        Keys.onReleased: event => console.log("LOOSE", event.key, event.modifiers)
    }
}
