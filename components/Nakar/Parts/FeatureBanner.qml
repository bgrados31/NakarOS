import QtQuick
import QtQuick.Shapes

// Featured banner on a home page. What is declared inside is the image; over it sit the text, the primary button,
// a side button, and with multiple `tabs`, tabs showing progress.
Item {
    id: banner
    default property alias art: scene.data
    property bool filled: true           // there is something to feature
    property string eyebrow: qsTr("Featured")
    property string date: ""
    property string title: ""
    property string kind: ""
    property string detail: ""
    property string tag: ""
    property string blurb: ""
    property string action: ""
    property string actionShort: ""      // when the long one does not fit
    property string actionIcon: "mark"
    property bool actionRing: true
    property string sideIcon: "folder"
    property var tabs: []
    property int pick: 0
    property real progress: 0
    property real textRight: width * 0.5 + 30      // how far the title reaches
    readonly property bool stacked: width < 640
    readonly property real stackedHeight: textCol.y + textCol.height + 16 + 50 + (tabs.length > 1 ? 70 : 24)
    readonly property real buttonsX: stacked ? width : buttons.x
    readonly property bool hovered: mouse.containsMouse
    signal opened()
    signal sideClicked()
    signal chosen(int index)
    clip: true

    Rectangle { anchors.fill: parent; color: Theme.dark ? Qt.darker(Theme.nav, 1.4) : Theme.tile }
    Item {
        anchors.fill: parent; anchors.margins: 1
        clip: true
        Item { id: scene; anchors.fill: parent }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Theme.navA(0.9) }
                GradientStop { position: 0.42; color: Theme.navA(Theme.dark ? 0.45 : 0.65) }
                GradientStop { position: 0.7; color: Theme.navA(0.05) }
            }
        }
        Rectangle {
            visible: banner.tabs.length > 1
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0.6; color: "transparent" }
                GradientStop { position: 1; color: Theme.navA(0.7) }
            }
        }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: banner.opened() }
    }
    // the frame: light border and, in angular themes, a gold line with marked corners
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(Theme.angular ? 0.55 : 0.15) }
    Rectangle { visible: Theme.angular; anchors.fill: parent; anchors.margins: 10; color: "transparent"; border.width: 1; border.color: Theme.fade(Theme.gold, 0.3) }
    Shape {
        visible: Theme.angular
        anchors.fill: parent; anchors.margins: 10
        ShapePath {
            strokeWidth: 2; strokeColor: Theme.fade(Qt.darker(Theme.gold, 1.15), 0.75); fillColor: "transparent"
            capStyle: ShapePath.FlatCap; joinStyle: ShapePath.MiterJoin
            PathSvg {
                readonly property real w: banner.width - 20
                readonly property real h: banner.height - 20
                path: "M0 18 V0 H18 M" + (w - 18) + " 0 H" + w + " V18 M" + w + " " + (h - 18) + " V" + h + " H" + (w - 18) + " M18 " + h + " H0 V" + (h - 18)
            }
        }
        ShapePath {
            strokeWidth: -1; fillColor: Theme.fade(Qt.darker(Theme.gold, 1.15), 0.6)
            PathSvg { readonly property real c: (banner.width - 20) / 2; path: "M" + (c - 70) + " 0 H" + (c + 70) + " L" + (c + 64) + " 4 H" + (c - 64) + " Z" }
        }
    }

    Column {
        id: textCol
        visible: banner.filled
        x: banner.stacked ? 20 : 30; y: 24
        readonly property real w: banner.stacked ? banner.width - 40 : Math.max(160, banner.textRight - x)
        Row {
            spacing: 8
            Text { text: banner.eyebrow; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 0.5 }
            Rectangle { visible: banner.date !== ""; width: 1; height: 11; color: Theme.lineA(0.5); anchors.verticalCenter: parent.verticalCenter }
            Text { text: banner.date; color: Theme.gold; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 0.5 }
        }
        Title {
            width: textCol.w; height: banner.width < 420 ? 48 : 68; verticalAlignment: Text.AlignVCenter
            fontSizeMode: Text.HorizontalFit; minimumPixelSize: 24
            text: banner.title; color: Theme.cream; size: banner.width < 420 ? 40 : 58
        }
        Row {
            spacing: 10
            Text { width: Math.min(implicitWidth, textCol.w - (size.visible ? size.width + 40 : 0)); elide: Text.ElideRight; text: banner.kind; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold; anchors.verticalCenter: parent.verticalCenter }
            RingIcon { visible: size.visible; anchors.verticalCenter: parent.verticalCenter }
            Text { id: size; visible: banner.detail !== "" && banner.width >= 300; text: banner.detail; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Medium; anchors.verticalCenter: parent.verticalCenter }
        }
        Item { width: 1; height: 12 }
        GoldTag { visible: text !== ""; text: banner.tag }
        Item { width: 1; height: 14 }
        Text {
            width: Math.min(320, banner.width * 0.3, textCol.w)
            wrapMode: Text.WordWrap; lineHeight: 1.15
            visible: !banner.stacked && banner.height > 290
            text: banner.blurb; color: Theme.creamA(0.9); font.family: Theme.ui; font.pixelSize: 12
        }
    }
    Note { visible: !banner.filled; text: qsTr("Nothing featured yet") }

    Row {
        id: buttons
        visible: banner.filled
        x: banner.stacked ? textCol.x : banner.width - width - 40
        y: banner.stacked ? textCol.y + textCol.height + 16 : banner.height * 0.66 - height
        spacing: 14
        readonly property bool roomy: banner.width >= 260
        MainButton {
            width: banner.stacked ? Math.min(230, banner.width - 2 * buttons.x - (buttons.roomy ? 64 : 0)) : 230
            text: width < 170 ? banner.actionShort || banner.action : banner.action
            icon: banner.actionIcon; ringed: banner.actionRing; iconSize: ringed ? 15 : 13; tracking: 0.5
            onClicked: banner.opened()
        }
        MainButton {
            visible: buttons.roomy && banner.sideIcon !== ""
            width: 50; ringed: false; icon: banner.sideIcon; iconSize: 20
            onClicked: banner.sideClicked()
        }
    }
    Row {
        id: tabRow
        visible: banner.tabs.length > 1
        anchors.horizontalCenter: parent.horizontalCenter
        y: banner.height - 58
        spacing: 10
        Repeater {
            model: banner.tabs
            delegate: Item {
                id: tab
                required property string modelData
                required property int index
                readonly property bool on: index === banner.pick
                width: Math.min(170, (banner.width - 40 - (banner.tabs.length - 1) * 10) / banner.tabs.length); height: 34
                Text {
                    visible: tab.width >= 64
                    width: Math.min(implicitWidth, tab.width); elide: Text.ElideRight
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: tab.modelData; color: tab.on ? Theme.teal : tabMouse.containsMouse ? Theme.white : Theme.cream
                    font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium; font.letterSpacing: 0.5
                }
                Rectangle {
                    anchors.bottom: parent.bottom; width: parent.width; height: 3; color: Theme.creamA(0.35)
                    Rectangle { visible: tab.on; width: parent.width * banner.progress; height: parent.height; color: Theme.teal }
                }
                MouseArea { id: tabMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: banner.chosen(tab.index) }
            }
        }
    }
}
