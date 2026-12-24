import QtQuick
import Nakar.Parts
import Nakar.Nacre

// An album or folder card: three fanned photos, name, and count. Without `album`, the create-new card.
Item {
    id: card
    required property var lib
    property var album: null
    readonly property var list: album ? album.items.slice(0, 3) : []
    signal opened()
    signal menu(real x, real y)
    height: width * 0.78 + 52
    component Face: RoundImage {
        id: face
        property var it: null
        property string thumb: ""
        property var asked: null
        function want() { if (asked) card.lib.drop(asked, face); asked = it; thumb = ""; if (it) card.lib.ask(it, face); }
        onItChanged: want()
        Component.onDestruction: if (asked) card.lib.drop(asked, face)
        source: thumb; pixels: 512; radius: 14
        zoom: mouse.containsMouse ? 1.05 : 1
    }
    Item {
        id: top
        width: parent.width; height: width * 0.78
        readonly property real g: 5
        readonly property bool many: card.list.length > 2
        Face { visible: !!card.album; width: top.many ? parent.width * 0.64 : parent.width; height: parent.height; it: card.list[0] || null; radius: 20; seed: card.album && !it ? card.album.name : ""; icon: it ? "" : "albums" }
        Face { visible: top.many; x: parent.width * 0.64 + top.g; width: parent.width - x; height: (parent.height - top.g) / 2; it: card.list[1] || null }
        Face { visible: top.many; x: parent.width * 0.64 + top.g; width: parent.width - x; y: height + top.g; height: (parent.height - top.g) / 2; it: card.list[2] || null }
        Rectangle {
            visible: !card.album
            anchors.fill: parent; radius: 20; color: Theme.creamA(mouse.containsMouse ? 0.10 : 0.05)
            Rectangle { anchors.centerIn: parent; width: 52; height: 52; radius: 26; color: Theme.fade(Theme.red, 0.18); VIcon { anchors.centerIn: parent; name: "plus"; size: 26; color: Theme.accentText } }
        }
    }
    Say { id: name; y: top.height + 9; width: parent.width; text: card.album ? card.album.name : qsTr("New album"); strong: 640; size: 15 }
    Say { anchors.top: name.bottom; anchors.topMargin: 1; width: parent.width; quiet: true; size: 12.5; text: card.album ? Format.plural(card.album.items.length, qsTr("item"), qsTr("items")) : qsTr("Group photos without moving them") }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton; onClicked: ev => ev.button === Qt.RightButton ? card.menu(ev.x, ev.y) : card.opened() }
}
