import QtQuick
import Nakar.Parts

// A setting with any control: its name on the left and, on the right, whatever goes inside (Segments, a button, a number…).
// Same height as Toggle and PickRow. If the control does not fit beside it, it drops to its own line; `below` is for full-width content.
Item {
    id: field
    default property alias controls: hand.data
    property alias below: under.data
    property string text: ""
    property string hint: ""
    property string value: ""            // the number or word accompanying the control
    readonly property real room: width - 20
    readonly property bool stack: hand.width > 0 && hand.width + (text ? Math.min(name.implicitWidth, room * 0.5) + 16 : 0) > room
    readonly property real first: text || hint || value || (!stack && hand.width > 0) ? 48 : 0
    readonly property real mid: stack ? hand.height + 8 : 0
    implicitHeight: Math.max(first, text || hint ? words.height + 14 : 0) + mid + (under.height > 0 ? under.height + (first || mid ? 10 : 16) : 0)
    width: parent ? parent.width : 0
    height: implicitHeight
    opacity: enabled ? 1 : 0.4
    Item {
        id: line
        x: 10; width: field.room; height: Math.max(field.first, field.text || field.hint ? words.height + 14 : 0)
        Column {
            id: words
            anchors.verticalCenter: parent.verticalCenter; spacing: 1
            width: parent.width - (more.visible ? more.width + 12 : 0) - (field.stack || hand.width <= 0 ? 0 : hand.width + 16)
            Say { id: name; width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 2; size: 13.5; strong: 580; text: field.text }
            Say { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 2; quiet: true; size: 12; text: field.hint }
        }
        Say { id: more; visible: text !== ""; anchors.verticalCenter: parent.verticalCenter; x: parent.width - width - (field.stack || hand.width <= 0 ? 0 : hand.width + 12); size: 13.5; strong: 500; color: Theme.muted; text: field.value }
    }
    Row { id: hand; spacing: 8; x: field.stack ? 10 : field.width - 10 - width; y: field.stack ? line.height : (line.height - height) / 2 }
    Column { id: under; x: 10; y: line.height + field.mid + (field.first || field.mid ? 0 : 8); width: field.room; spacing: 8 }
}
