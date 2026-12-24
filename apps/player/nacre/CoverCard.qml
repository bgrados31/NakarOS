import QtQuick
import Nakar.Parts
import Nakar.Nacre

// An album, artist (round), playlist, or track. Click opens it; the hover button plays it.
Item {
    id: card
    required property var win
    property var thing: null
    readonly property bool round: !!thing && thing.kind === "artist"
    readonly property bool sounding: !!thing && !!win.cur && win.listId === thing.id
    signal opened()
    signal played()
    signal menu(real x, real y)
    height: width + 50
    Accessible.role: Accessible.Button; Accessible.name: thing ? thing.title : ""
    RoundImage {
        id: pic
        width: parent.width; height: width
        radius: card.round ? width / 2 : Math.min(22, width * 0.12)
        source: card.thing && card.thing.cover ? Format.url(card.thing.cover) : ""
        seed: card.thing ? card.thing.title : ""; icon: card.thing ? card.thing.icon || (card.round ? "person" : "music") : ""
        zoom: mouse.containsMouse ? 1.04 : 1
    }
    Say { id: name; y: pic.height + 9; width: parent.width; horizontalAlignment: card.round ? Text.AlignHCenter : Text.AlignLeft; strong: 640; text: card.thing ? card.thing.title : ""; color: card.sounding ? Theme.accentText : Theme.cream }
    Say { anchors.top: name.bottom; anchors.topMargin: 1; width: parent.width; horizontalAlignment: name.horizontalAlignment; quiet: true; size: 12.5; text: card.thing ? card.thing.text || "" : "" }
    MouseArea {
        id: mouse
        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: ev => ev.button === Qt.RightButton ? card.menu(ev.x, ev.y) : card.opened()
    }
    Item {
        readonly property bool up: mouse.containsMouse || go.hot || card.sounding
        width: 46; height: 46; x: pic.width - width - (card.round ? width * 0.1 : 10); y: pic.height - height - (up ? 10 : 2)
        opacity: up ? 1 : 0; visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 140 } }
        Behavior on y { enabled: !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
        RoundButton { id: go; size: 46; filled: true; icon: card.sounding && card.win.playing ? "pause" : "play"; onClicked: card.sounding ? card.win.toggle() : card.played() }
    }
}
