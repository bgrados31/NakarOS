import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Nakar.Parts

// A file as a card: its thumbnail or icon, the name below, and a format badge colored by its kind.
// On hover or selection it also shows its size.
Item {
    id: card
    required property var app
    required property var entry
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property bool focused: app.sel.focusPath === entry.path
    readonly property bool lit: pick.hovered || picked
    readonly property real s: width / 250
    // currently being copied here: progress, or −1
    readonly property real writing: { const w = app.engine.writing[entry.path]; return w === undefined ? -1 : w; }
    readonly property real ghost: writing >= 0 ? 0.35 : 1
    readonly property color line: pick.dropHot ? Theme.red : picked ? Theme.cream : pick.hovered ? Theme.creamA(0.45) : focused ? Theme.creamA(0.35) : Theme.edge
    opacity: app.clip.isCut(entry.path) ? 0.4 : 1

    Rectangle {
        anchors.fill: parent
        radius: Theme.radius
        gradient: Gradient {
            GradientStop { position: 0; color: card.lit || pick.dropHot ? Theme.mix(Theme.tile, Theme.cream, 0.1) : Theme.tile }
            GradientStop { position: 1; color: card.lit ? Theme.mix(Theme.tileLow, Theme.cream, 0.06) : Theme.tileLow }
        }
        border.width: Theme.angular || card.picked || pick.dropHot ? 2 : 1; border.color: Theme.angular || card.lit || card.focused || pick.dropHot ? card.line : Theme.creamA(0.08)
    }
    // in angular themes the bottom border is split into three, with the center red when selected
    Item {
        visible: Theme.angular
        anchors.left: parent.left; anchors.right: parent.right; anchors.bottom: parent.bottom; height: 2
        Rectangle { x: parent.width * 0.245; width: parent.width * 0.51; height: 2; color: Theme.tileLow }
        Rectangle { x: parent.width * 0.27; width: parent.width * 0.46; height: 2; color: card.picked ? Theme.red : pick.hovered ? Theme.cream : Theme.creamA(0.5) }
    }
    Rectangle { visible: card.writing >= 0; anchors.left: parent.left; anchors.bottom: parent.bottom; height: 3; width: parent.width * Math.max(0, card.writing); color: Theme.red; Behavior on width { NumberAnimation { duration: 240 } } }

    Item {
        id: stage
        opacity: card.ghost
        anchors.horizontalCenter: parent.horizontalCenter; y: 12 * card.s
        width: parent.width * 0.6; height: parent.height * 0.56
        Image {
            id: thumb
            anchors.fill: parent
            fillMode: Image.PreserveAspectFit; asynchronous: true; smooth: true; mipmap: true; autoTransform: true
            sourceSize.height: Math.round(card.height * 1.4)
            source: card.app.listing.picture(card.entry)
            visible: !Theme.angular
        }
        MultiEffect {
            visible: Theme.angular && thumb.status === Image.Ready
            source: thumb; anchors.fill: thumb
            shadowEnabled: true; shadowColor: "#000000"; shadowOpacity: 0.65; shadowBlur: 0.6; shadowVerticalOffset: 3 * card.s
            scale: pick.hovered ? 1.03 : 1
            Behavior on scale { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
        }
        VIcon {
            anchors.centerIn: parent
            visible: thumb.status !== Image.Ready
            name: card.entry.icon; size: Math.min(44 * card.s, parent.height); color: Theme.angular ? Theme.cream : Kinds.tint(card.entry.cat, card.entry.suffix)
            opacity: card.lit ? 1 : 0.82
        }
    }

    Text {
        id: label
        opacity: card.ghost
        anchors.left: parent.left; anchors.bottom: parent.bottom; anchors.leftMargin: 14 * card.s; anchors.bottomMargin: 10 * card.s
        width: parent.width - 28 * card.s - charm.width
        text: card.entry.name; elide: Text.ElideMiddle
        color: card.lit || !Theme.angular ? Theme.cream : Theme.muted
        font.family: Theme.ui; font.weight: Font.Medium; font.pixelSize: Math.round((Theme.angular ? 11 : 12) * card.s); font.letterSpacing: Theme.angular ? 0.5 : 0
        font.capitalization: Theme.angular ? Font.AllUppercase : Font.MixedCase
    }
    Text {
        visible: (card.lit || card.entry.broken) && text !== ""
        anchors.left: label.left; anchors.bottom: label.top; anchors.bottomMargin: 1; width: label.width
        text: card.entry.meta; elide: Text.ElideRight
        color: card.entry.broken ? Theme.danger : Theme.muted; font.family: Theme.cond; font.pixelSize: Math.round(11 * card.s); font.letterSpacing: Theme.angular ? 0.5 : 0
    }
    VIcon { visible: card.app.isStarred(card.entry.path); x: 10 * card.s; y: 9 * card.s; name: "star"; size: Math.round(13 * card.s); color: Theme.gold }

    // the badge, which in angular themes hangs from a ring and swings on hover
    Item {
        id: charm
        readonly property string format: !card.entry.broken && card.entry.suffix.length <= 6 ? card.entry.suffix.toUpperCase() : ""
        readonly property color tint: card.entry.broken ? Theme.danger : Kinds.tint(card.entry.cat, card.entry.suffix)
        readonly property color ink: tint.hslLightness > 0.62 ? "#14191f" : "#ffffff"
        opacity: card.ghost
        anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.rightMargin: 12 * card.s; anchors.bottomMargin: 10 * card.s
        width: tag.width; height: 40 * card.s
        transformOrigin: Item.Top
        rotation: pick.hovered && Theme.angular ? 7 : 0
        Behavior on rotation { NumberAnimation { duration: 450; easing.type: Easing.OutBack; easing.overshoot: 3 } }
        Rectangle { visible: Theme.angular; anchors.horizontalCenter: parent.horizontalCenter; width: 7 * card.s; height: width; radius: width / 2; color: "transparent"; border.width: 1.5; border.color: Theme.gold }
        Rectangle { visible: Theme.angular; anchors.horizontalCenter: parent.horizontalCenter; y: 7 * card.s; width: 1.5; height: parent.height - tag.height - y; color: Theme.creamA(0.45) }
        Item {
            id: tag
            anchors.bottom: parent.bottom
            width: Math.max(22 * card.s, charm.format ? word.implicitWidth + 9 * card.s : 0); height: 15 * card.s
            Rectangle { visible: !Theme.angular; anchors.fill: parent; radius: height / 3; color: charm.tint }
            Shape {
                visible: Theme.angular
                anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                ShapePath {
                    fillColor: charm.tint; strokeWidth: -1; startX: 0; startY: 0
                    PathLine { x: tag.width - 4 * card.s; y: 0 }
                    PathLine { x: tag.width; y: 4 * card.s }
                    PathLine { x: tag.width; y: tag.height }
                    PathLine { x: 0; y: tag.height }
                    PathLine { x: 0; y: 0 }
                }
            }
            VIcon { visible: !charm.format; anchors.centerIn: parent; name: card.entry.broken ? "close" : card.entry.icon; size: 11 * card.s; color: charm.ink }
            Text {
                id: word
                visible: charm.format !== ""
                anchors.centerIn: parent; anchors.verticalCenterOffset: Theme.angular ? 0.5 : 0
                text: charm.format; color: charm.ink; font.family: Theme.cond; font.weight: Font.Bold; font.pixelSize: Math.max(7, Math.round(9.5 * card.s)); font.letterSpacing: 0.4
            }
        }
    }
    Pick { id: pick; app: card.app; entry: card.entry; face: card }
}
