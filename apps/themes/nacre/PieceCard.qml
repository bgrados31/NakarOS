import QtQuick
import Nakar.Parts
import Nakar.Nacre

// A theme, a wallpaper or a lock screen: how it looks and, under it, its name and who made it.
Item {
    id: card
    required property var app
    property var piece: ({ kind: "theme" })
    readonly property bool dark: app.dark
    readonly property bool waiting: app.busy === piece.kind + ":" + piece.id && !piece.own
    objectName: "edge"
    height: Math.round(width * 9 / 16) + 48
    activeFocusOnTab: true
    Accessible.role: Accessible.Button; Accessible.name: piece.name || ""
    Keys.onReturnPressed: app.open(piece)
    Keys.onSpacePressed: app.open(piece)

    Item {
        id: view
        width: parent.width; height: Math.round(width * 9 / 16)
        Loader { anchors.fill: parent; sourceComponent: card.piece.kind === "theme" ? desk : card.piece.kind === "lock" && card.piece.style ? lock : photo }
        Rectangle { anchors.fill: parent; radius: Theme.r(20); color: "transparent"; border { width: card.piece.on || card.activeFocus ? 3 : mouse.containsMouse ? 2 : 1; color: card.piece.on || card.activeFocus ? Theme.red : Theme.creamA(mouse.containsMouse ? 0.3 : 0.08) } }
        Rectangle { visible: !!card.piece.on; anchors { right: parent.right; top: parent.top; margins: 12 } width: 26; height: 26; radius: Theme.r(13); color: Theme.red; VIcon { anchors.centerIn: parent; name: "check"; size: 15; color: Theme.redText } }
    }
    Component { id: desk; ThemeScene { live: false; islands: !(card.piece.meta && card.piece.meta.angular); darkMode: card.dark; meta: card.piece.meta } }
    Component { id: lock; LockScene { dark: card.dark; style: card.piece.style; pal: card.app.pal; back: (card.dark && card.piece.night ? card.piece.night : card.piece.day) || (card.piece.own ? card.app.back : "") } }
    Component {
        id: photo
        Item {
            readonly property bool night: card.dark && !!card.piece.night      // at night, the one for the night, and the other in the corner
            readonly property int seal: card.width < 220 ? 28 : 40
            function url(p) { return !p ? "" : p.indexOf("://") >= 0 ? p : Format.url(p); }
            RoundImage { anchors.fill: parent; radius: Theme.r(20); pixels: 640; seed: card.piece.name; source: parent.url(night ? card.piece.night : card.piece.day) }
            Item {
                visible: !!card.piece.night
                anchors { right: parent.right; bottom: parent.bottom; margins: card.width < 220 ? 8 : 12 } width: parent.seal; height: width
                RoundImage { anchors.fill: parent; radius: width / 2; pixels: 160; source: parent.visible ? parent.parent.url(parent.parent.night ? card.piece.day : card.piece.night) : "" }
                Rectangle { anchors.fill: parent; radius: width / 2; color: "transparent"; border { width: 2; color: "#ccffffff" } }
            }
        }
    }
    Say { id: name; y: view.height + 8; width: parent.width - (tag.visible ? tag.width + 8 : 0); size: 14; strong: 640; text: card.piece.name || "" }
    Say { y: view.height + 28; width: name.width; quiet: true; size: 12.5; text: card.piece.on ? qsTr("In use") : card.piece.author ? qsTr("By %1").arg(card.piece.author) : qsTr("Yours") }
    // one quiet word about what sets it apart: it has a new version, it includes code or it is already here
    Rectangle {
        id: tag
        readonly property string word: card.waiting ? qsTr("Getting it…") : card.piece.newer ? qsTr("New version") : card.piece.code ? qsTr("Includes code") : card.piece.here ? qsTr("You have it") : ""
        visible: word !== ""
        anchors.right: parent.right; y: view.height + 12
        width: tell.implicitWidth + 20; height: 26; radius: Theme.r(13)
        color: Theme.fade(card.piece.code && !card.piece.newer ? Theme.gold : Theme.teal, Theme.dark ? 0.2 : 0.14)
        Say { id: tell; anchors.centerIn: parent; size: 12; strong: 620; text: tag.word }
    }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: card.app.open(card.piece) }
}
