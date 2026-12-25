import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Offer-style app card: category tier vertical gradient with two faint diagonal stripes,
// centered large icon with subtle hover zoom, top-right status diamond (teal installed / amber update),
// translucent bottom bar with mixed-case name, summary, and monthly installs or badges.
Item {
    id: tile
    required property var app
    required property var item
    readonly property var tier: ST.tierOf(item.category || "", Theme)
    readonly property var act: app.actionState(item)
    readonly property bool owned: act.kind === "open" || act.kind === "update"
    readonly property bool outdated: act.kind === "update"
    readonly property bool busy: act.kind === "busy"
    readonly property bool tall: height >= 150
    readonly property bool hot: ma.containsMouse
    signal clicked()

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: tile.tier[0] }
            GradientStop { position: 1; color: tile.tier[1] }
        }
    }
    Shape {
        anchors.fill: parent
        clip: true
        ShapePath {
            strokeWidth: -1
            fillColor: Qt.rgba(1, 1, 1, 0.035)
            PathSvg { path: "M" + tile.width * 0.1 + " 0 H" + tile.width * 0.3 + " L" + tile.width * 0.12 + " " + tile.height + " H0 V" + tile.height * 0.6 + " Z" }
        }
        ShapePath {
            strokeWidth: -1
            fillColor: Qt.rgba(1, 1, 1, 0.025)
            PathSvg { path: "M" + tile.width * 0.62 + " 0 H" + tile.width * 0.7 + " L" + tile.width * 0.5 + " " + tile.height + " H" + tile.width * 0.42 + " Z" }
        }
    }

    // Centered app icon (zooms subtly on hover)
    AppArt {
        id: icon
        anchors.horizontalCenter: parent.horizontalCenter
        readonly property int side: Math.round(Math.max(24, Math.min(96, tile.height - (tile.tall ? 78 : 50))))
        y: Math.round(Math.max(8, (tile.height - bottomBar.height - side) / 2 - 2))
        width: side
        height: side
        app: tile.app
        sourceUrl: tile.item.icon || ""
        fallbackText: tile.item.name || "?"
        tint: tile.tier[2]
        diamondFallback: true
        scale: tile.hot ? 1.08 : 1
        Behavior on scale { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
    }

    // Nix source tag (top-left, only for Nix packages)
    Rectangle {
        visible: tile.item.origin === "nix"
        x: 8; y: 8
        width: nixT.implicitWidth + 12
        height: 20
        color: Theme.navA(0.82)
        border.width: 1
        border.color: Theme.violet
        Text {
            id: nixT
            anchors.centerIn: parent
            text: "NIX"
            color: Theme.violet
            font.family: Theme.ui
            font.pixelSize: 10
            font.weight: Font.Bold
            font.letterSpacing: 1
        }
    }

    // Owned / update waiting: rotated diamond badge in top-right corner
    Item {
        visible: (tile.owned || tile.outdated) && !tile.busy
        x: parent.width - 30; y: 10
        width: 20; height: 20
        Rectangle {
            anchors.centerIn: parent
            width: 15; height: 15
            rotation: 45
            color: tile.outdated ? ST.amber(Theme) : Theme.teal
        }
        VIcon {
            anchors.centerIn: parent
            name: tile.outdated ? "download" : "check"
            size: 10
            color: Theme.nav
        }
    }

    // Translucent bottom bar
    Rectangle {
        id: bottomBar
        anchors.bottom: parent.bottom
        width: parent.width
        height: tile.tall ? 54 : 34
        color: Qt.rgba(0, 0, 0, 0.22)
        Column {
            x: 14
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(40, parent.width - 28 - (rightInfo.visible ? rightInfo.width + 10 : 0))
            spacing: 1
            Text {
                width: parent.width
                elide: Text.ElideRight
                text: tile.item.name || ""
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 14
                font.weight: Font.DemiBold
            }
            Text {
                visible: tile.tall && text !== ""
                width: parent.width
                elide: Text.ElideRight
                text: tile.item.summary || tile.item.equivalenceNote || ""
                color: Theme.creamA(0.6)
                font.family: Theme.ui
                font.pixelSize: 11
                font.weight: Font.Medium
            }
        }

        // Right side: active job, monthly installs count, or Nix/verified indicator
        Row {
            id: rightInfo
            readonly property int pop: tile.item.popularity || 0
            readonly property bool showPop: !tile.busy && tile.width >= 180 && pop > 0
            readonly property bool showNotice: !tile.busy && (!!tile.item.insecure || !!tile.item.notFree)
            readonly property bool showVerified: !tile.busy && !showPop && !showNotice && !!tile.item.verified
            visible: tile.busy || showPop || showNotice || showVerified
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 5
            VIcon {
                visible: rightInfo.showPop
                anchors.verticalCenter: parent.verticalCenter
                name: "home"
                size: 14
                color: Theme.cream
            }
            Text {
                visible: rightInfo.showPop
                anchors.verticalCenter: parent.verticalCenter
                text: FS.shortNum(rightInfo.pop)
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 15
                font.weight: Font.DemiBold
            }
            VIcon {
                visible: rightInfo.showVerified
                anchors.verticalCenter: parent.verticalCenter
                name: "shield"
                size: 14
                color: Theme.teal
            }
            Text {
                visible: tile.busy || rightInfo.showNotice
                anchors.verticalCenter: parent.verticalCenter
                text: tile.busy ? tile.act.label.toUpperCase()
                    : tile.item.insecure ? qsTr("Warning").toUpperCase()
                    : qsTr("Proprietary").toUpperCase()
                color: tile.busy ? Theme.teal : tile.item.insecure ? Theme.danger : ST.amber(Theme)
                font.family: Theme.ui
                font.pixelSize: 11
                font.weight: Font.Bold
                font.letterSpacing: 0.8
            }
        }

        Rectangle {
            visible: tile.busy
            anchors.bottom: parent.bottom
            height: 3
            width: parent.width * (tile.act.progress >= 0 ? tile.act.progress : 0.35)
            color: Theme.teal
            Behavior on width { NumberAnimation { duration: 200 } }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.width: tile.hot ? 2 : 1
        border.color: tile.hot ? ST.tealHi(Theme) : Theme.lineA(0.12)
    }
    MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tile.clicked() }
}
