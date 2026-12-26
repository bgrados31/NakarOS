import QtQuick
import Nakar.Parts
import Nakar.Files

// A file as an item in a store bundle: plate tinted from the bottom with its class color, its icon, name, and
// size. The corner diamond selects it.
Item {
    id: card
    required property var app
    required property var entry
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool lit: pick.hovered || mark.containsMouse
    // store content tiers
    readonly property color tier: ({ dir: "#009587", image: "#d1548d", video: "#f5955b", audio: "#5a9fe2", doc: "#5a9fe2", code: "#fad663", archive: "#fad663", app: "#f5955b" })[entry.cat] || "#7d8792"
    readonly property string where: app.mode === "home" ? entry.meta : app.query && Format.parent(entry.path) !== "/" ? qsTr("in %1").arg(Format.parent(entry.path).slice(1)) : ""
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Qt.rgba(0.09, 0.13, 0.17, 0.95) }
            GradientStop { position: 1; color: Qt.rgba(card.tier.r * 0.35, card.tier.g * 0.35, card.tier.b * 0.35, 0.95) }
        }
        border.width: card.picked || pick.dropHot ? 2 : 1
        border.color: card.picked || pick.dropHot ? Theme.teal : card.lit || card.app.sel.focusPath === card.entry.path ? Theme.creamA(0.5) : Theme.lineA(0.08)
        Behavior on border.color { ColorAnimation { duration: 120 } }
    }
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 3; color: card.tier }
    Item {
        anchors.horizontalCenter: parent.horizontalCenter; y: 12; width: parent.width - 72; height: Math.max(24, parent.height - (card.where ? 92 : 80))
        scale: card.lit ? 1.08 : 1
        Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
        Image { id: thumb; anchors.fill: parent; fillMode: Image.PreserveAspectFit; asynchronous: true; autoTransform: true; mipmap: true; sourceSize.height: 200; source: card.app.listing.picture(card.entry) }
        VIcon { visible: thumb.status !== Image.Ready; anchors.centerIn: parent; name: card.entry.icon; size: Math.min(40, parent.height); color: card.lit ? Theme.white : Theme.cream }
    }
    Column {
        x: 12; width: parent.width - 24; anchors.bottom: parent.bottom; anchors.bottomMargin: 16; spacing: card.where !== "" ? 2 : 4
        Text { width: parent.width; elide: Text.ElideMiddle; text: card.entry.name; color: Theme.white; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
        Text { visible: card.where !== ""; width: parent.width; elide: Text.ElideMiddle; text: card.where; color: Theme.creamA(0.5); font.family: Theme.ui; font.pixelSize: 10 }
        Text {
            width: parent.width; elide: Text.ElideRight
            readonly property real bytes: card.entry.isDir ? card.entry.bytes || 0 : card.entry.size
            text: Kinds.info[card.entry.cat].one + "  ·  " + Format.human(bytes)
            color: card.tier; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 0.8
        }
    }
    Pick { id: pick; app: card.app; entry: card.entry; face: card }
    VIcon { visible: !!card.entry.locked; x: 10; y: 8; name: "lock"; size: 12; color: Theme.violet }
    Rectangle {
        visible: card.app.mode === "open" || (card.app.mode === "make" && (card.picked || card.lit))
        x: parent.width - 24; y: 10; width: 12; height: 12; rotation: 45
        color: card.picked ? Theme.teal : mark.containsMouse ? Theme.fade(Theme.teal, 0.3) : "transparent"
        border.width: 1.5; border.color: card.picked || mark.containsMouse ? Theme.teal : Theme.creamA(0.45)
        Behavior on color { ColorAnimation { duration: 120 } }
    }
    MouseArea { id: mark; visible: card.app.mode !== "home"; x: parent.width - 36; width: 36; height: 36; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { card.app.sel.toggle(card.entry.path); card.app.refocus(); } }
}
