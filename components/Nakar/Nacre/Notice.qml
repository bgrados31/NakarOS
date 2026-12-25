import QtQuick
import Nakar.Parts

// Something worth knowing, with its color, and at most one button.
Item {
    id: note
    property string icon: "info"
    property color ink: Theme.teal
    property string title: ""
    property string text: ""
    property string action: ""
    property bool strong: false
    signal clicked()
    objectName: "wide"
    width: parent ? parent.width : 0
    readonly property bool wrap: width < 560
    height: words.height + 32 + (wrap && go.visible ? go.height + 12 : 0)
    Rectangle { anchors.fill: parent; radius: Theme.r(20); color: Theme.fade(note.ink, Theme.dark ? 0.14 : 0.1); border.width: 1; border.color: Theme.angular ? Theme.creamA(0.1) : Theme.fade(note.ink, 0.35) }
    Rectangle { visible: Theme.angular; width: 3; height: parent.height; color: note.ink }
    VIcon { x: 16; y: 16; name: note.icon; size: 20; color: note.ink }
    Column {
        id: words
        x: 52; y: 16; spacing: 3
        width: parent.width - x - 16 - (go.visible && !note.wrap ? go.width + 16 : 0)
        Say { visible: text !== ""; width: parent.width; size: 14.5; strong: 660; text: note.title }
        Say { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; size: 13; lineHeight: 1.2; text: note.text }
    }
    RoundButton {
        id: go
        visible: note.action !== ""
        x: note.wrap ? words.x : parent.width - width - 16; y: note.wrap ? words.y + words.height + 12 : (parent.height - height) / 2
        filled: note.strong; soft: true; label: note.action; onClicked: note.clicked()
    }
}
