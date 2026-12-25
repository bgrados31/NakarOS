import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../Detail.js" as Detail

// Right-hand card: selection (or folder) info, details, two buttons, and recently opened items below.
// In a short window, height is allocated by priority: buttons, preview image, details, title, and recents.
Item {
    id: panel
    required property var app
    readonly property alias recents: recents
    readonly property var d: Detail.build(app)
    readonly property bool named: height >= 300
    readonly property real base: 22 + (named ? 58 : 0) + 34 + 32
    readonly property bool pictured: height - base >= 150
    readonly property int shown: !pictured ? 0 : Math.max(0, Math.min(d.rows.length, Math.floor((height - base - 170) / 30)))
    readonly property real fixed: base + (shown ? 16 + shown * 30 : 0)
    // recents, if they leave 200 px for the image: four rows, or two
    readonly property int least: shown < d.rows.length ? 0 : [4, 2].find(k => height - fixed - recents.heightOf(k) - 40 >= 200) || 0

    Column {
        id: main
        anchors.left: parent.left; anchors.right: parent.right; anchors.margins: 24; y: 22
        spacing: 16
        Title { visible: panel.named; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: panel.d.heading; size: 34; color: Theme.cream }
        Item {
            id: card
            visible: panel.pictured
            anchors.horizontalCenter: parent.horizontalCenter
            readonly property real tip: Theme.angular ? 34 : 0
            height: Math.min(330, Math.max(150, panel.height - panel.fixed - (panel.least ? recents.heightOf(panel.least) + 40 : 0)))
            width: Theme.angular ? Math.round(228 * Math.min(1, height / 250)) : parent.width
            Rectangle { visible: !Theme.angular; anchors.fill: parent; radius: Theme.radius; color: Theme.panel; border.width: 1; border.color: Theme.creamA(0.12) }
            Shape {
                visible: Theme.angular
                anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                ShapePath {
                    fillColor: Theme.tileLow; strokeColor: Theme.creamA(0.35); strokeWidth: 1; startX: 0.5; startY: 0.5
                    PathLine { x: card.width - 0.5; y: 0.5 }
                    PathLine { x: card.width - 0.5; y: card.height - card.tip }
                    PathLine { x: card.width / 2; y: card.height - 0.5 }
                    PathLine { x: 0.5; y: card.height - card.tip }
                    PathLine { x: 0.5; y: 0.5 }
                }
            }
            Item {
                id: art
                anchors.left: parent.left; anchors.right: parent.right; anchors.top: parent.top; anchors.margins: 6
                height: parent.height - card.tip - 52; clip: true
                Rectangle { anchors.fill: parent; radius: Math.max(0, Theme.radius - 4); gradient: Gradient { GradientStop { position: 0; color: Theme.own.streak ? Theme.mix(Theme.tile, Theme.own.streak, 0.2) : Theme.mix(Theme.tile, panel.d.tint, 0.14) } GradientStop { position: 1; color: Theme.tileLow } } }
                Repeater {      // diagonal hatch
                    model: Theme.angular ? 14 : 0
                    Rectangle { required property int index; x: -art.height + index * 34; y: art.height / 2; width: art.height * 2.2; height: 1; rotation: -45; color: Theme.creamA(0.05) }
                }
                Image {
                    id: big
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop; asynchronous: true; autoTransform: true; sourceSize.height: 640
                    source: panel.app.listing.picture(panel.d.pic)
                    visible: status === Image.Ready
                }
                VIcon { visible: !big.visible; anchors.centerIn: parent; name: panel.d.icon; size: Math.min(92, parent.height * 0.6); color: Theme.angular ? Theme.cream : panel.d.tint; opacity: 0.9 }
                Rectangle { visible: Theme.angular; anchors.bottom: parent.bottom; width: parent.width; height: 60; gradient: Gradient { GradientStop { position: 0; color: Theme.fade(Theme.tileLow, 0) } GradientStop { position: 1; color: Theme.tileLow } } }
            }
            Rectangle {
                visible: panel.d.badge !== ""
                anchors.horizontalCenter: parent.horizontalCenter; anchors.verticalCenter: parent.top
                width: badge.implicitWidth + 24; height: 22; radius: Math.min(Theme.radius, 11); color: Theme.nav; border.width: 1; border.color: Theme.creamA(0.4)
                Text { id: badge; anchors.centerIn: parent; text: panel.d.badge; color: Theme.cream; font.family: Theme.cond; font.weight: Font.Bold; font.pixelSize: 12; font.letterSpacing: Theme.angular ? 1.5 : 0.4 }
            }
            Column {
                anchors.left: parent.left; anchors.right: parent.right; anchors.top: art.bottom; anchors.topMargin: 2; anchors.leftMargin: Theme.angular ? 28 : 14; anchors.rightMargin: anchors.leftMargin
                spacing: 1
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: panel.d.title; elide: Text.ElideMiddle; color: Theme.cream; font.family: Theme.ui; font.weight: Font.DemiBold; font.pixelSize: 15 }
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: panel.d.sub; elide: Text.ElideMiddle; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11 }
            }
            Repeater {      // the two red pieces at the tip
                model: Theme.angular ? 2 : 0
                Shape {
                    required property int index
                    anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                    readonly property real side: index ? card.width - 4 : 4
                    readonly property real inner: index ? card.width - 22 : 22
                    ShapePath {
                        fillColor: Theme.red; strokeWidth: -1; startX: side; startY: card.height - card.tip - 40
                        PathLine { x: inner; y: card.height - card.tip - 4 }
                        PathLine { x: side; y: card.height - card.tip - 2 }
                        PathLine { x: side; y: card.height - card.tip - 40 }
                    }
                }
            }
        }
        Column {
            visible: panel.shown > 0
            width: parent.width
            Repeater { model: panel.d.rows.slice(0, panel.shown); DataRow { required property var modelData; width: parent.width; height: 30; name: modelData[0]; value: modelData[1]; alignRight: true; nameWidth: 100; maxLines: 1 } }
        }
        Row {
            id: feet
            readonly property var all: [panel.d.first, panel.d.second].filter(x => x)
            readonly property int letters: all.reduce((n, x) => n + x[0].length + 4, 0)
            width: parent.width; spacing: 8
            Repeater { model: feet.all; TextButton { id: foot; required property var modelData; required property int index; width: (feet.width - (feet.all.length - 1) * 8) * (modelData[0].length + 4) / feet.letters; text: modelData[0]; filled: index === 0; onClicked: { const p = foot.mapToItem(null, 0, foot.height + 4), m = panel.app.menu; m.lastX = p.x; m.lastY = p.y; panel.app.actions.act(modelData[1]); } } }
        }
    }
    Recents { id: recents; app: panel.app; visible: panel.least > 0; anchors.left: parent.left; anchors.right: parent.right; anchors.margins: 24; y: main.y + main.height + 26; room: panel.height - y - 14 }
}
