import QtQuick
import Nakar.Parts

// An empty page: what happened and what you can do.
Column {
    id: blank
    property string icon: "image"
    property string title: ""
    property string text: ""
    property string action: ""
    signal clicked()
    anchors.centerIn: parent
    width: Math.min(380, parent ? parent.width - 40 : 380)
    spacing: 10
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        width: 84; height: 84; radius: 42; color: Theme.creamA(0.06)
        VIcon { anchors.centerIn: parent; name: blank.icon; size: 38; weight: 1.5; color: Theme.muted }
    }
    Item { width: 1; height: 2 }
    Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; title: true; size: 21; text: blank.title }
    Say { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; lineHeight: 1.2; text: blank.text }
    Item { visible: blank.action !== ""; width: 1; height: 4 }
    RoundButton { visible: blank.action !== ""; anchors.horizontalCenter: parent.horizontalCenter; label: blank.action; filled: true; size: 40; onClicked: blank.clicked() }
}
