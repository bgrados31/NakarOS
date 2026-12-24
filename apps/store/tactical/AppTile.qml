import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS

// Angular store-deal-style card: no fake coins or prices, colors always from Theme.
Item {
    id: tile
    required property var app
    required property var item
    readonly property color accent: FS.tierAccent(item.category || "", Theme)
    readonly property color high: Theme.mix(Theme.tile, accent, 0.22)
    readonly property color low: Theme.mix(Theme.tileLow, Theme.nav, 0.35)
    readonly property var act: app.actionState(item)
    readonly property bool tall: height >= 150
    readonly property bool hot: ma.containsMouse
    signal clicked()

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: tile.hot ? Theme.mix(tile.high, Theme.teal, 0.12) : tile.high }
            GradientStop { position: 1; color: tile.low }
        }
    }
    Shape {
        anchors.fill: parent; clip: true
        ShapePath {
            strokeWidth: -1; fillColor: Theme.lineA(0.04)
            PathSvg { path: "M" + tile.width * 0.1 + " 0 H" + tile.width * 0.3 + " L" + tile.width * 0.12 + " " + tile.height + " H0 V" + tile.height * 0.6 + " Z" }
        }
    }

    // Centered icon (diamond when there is no image; does not move on hover)
    AppArt {
        id: icon
        anchors.horizontalCenter: parent.horizontalCenter
        readonly property int side: Math.round(Math.max(32, Math.min(80, tile.height - (tile.tall ? 80 : 52))))
        y: Math.round(Math.max(12, (tile.height - bottomBar.height - side) / 2))
        width: side; height: side
        app: tile.app
        sourceUrl: tile.item.icon || ""
        fallbackText: tile.item.name || "?"
        tint: tile.accent
        diamondFallback: true
    }

    // Nix source badge (if applicable)
    Rectangle {
        visible: tile.item.origin === "nix"
        x: 8; y: 8; width: nixT.implicitWidth + 12; height: 20
        color: Theme.navA(0.82); border.width: 1; border.color: Theme.violet
        Text { id: nixT; anchors.centerIn: parent; text: "NIX"; color: Theme.violet; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 1 }
    }

    // Top-right status diamond (installed / update)
    Item {
        visible: tile.act.kind === "open" || tile.act.kind === "update"
        x: parent.width - 28; y: 8; width: 20; height: 20
        Rectangle { anchors.centerIn: parent; width: 14; height: 14; rotation: 45; color: tile.act.kind === "update" ? Theme.gold : Theme.teal }
        VIcon { anchors.centerIn: parent; name: tile.act.kind === "update" ? "download" : "check"; size: 9; color: Theme.nav }
    }

    // Franja inferior
    Rectangle {
        id: bottomBar
        anchors.bottom: parent.bottom; width: parent.width; height: tile.tall ? 56 : 40
        color: Theme.navA(0.48)
        Column {
            x: 12; anchors.verticalCenter: parent.verticalCenter
            width: Math.max(40, parent.width - 24 - (rightTag.visible ? rightTag.width + 8 : 0))
            spacing: 2
            Text {
                width: parent.width; elide: Text.ElideRight
                text: (tile.item.name || "").toUpperCase()
                color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 0.5
            }
            Text {
                visible: tile.tall && text !== ""
                width: parent.width; elide: Text.ElideRight
                text: tile.item.summary || tile.item.equivalenceNote || ""
                color: Theme.creamA(0.68); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Medium
            }
        }
        // Real badge (verified, progress, or Nix notification)
        Row {
            id: rightTag
            visible: tile.act.kind === "busy" || !!tile.item.verified || !!tile.item.insecure || !!tile.item.notFree
            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            VIcon {
                visible: tile.act.kind !== "busy" && !!tile.item.verified
                anchors.verticalCenter: parent.verticalCenter
                name: "shield"; size: 13; color: Theme.teal
            }
            Text {
                visible: tile.act.kind === "busy" || !!tile.item.insecure || !!tile.item.notFree
                anchors.verticalCenter: parent.verticalCenter
                text: tile.act.kind === "busy" ? tile.act.label.toUpperCase() : tile.item.insecure ? "AVISO" : "NO LIBRE"
                color: tile.act.kind === "busy" ? Theme.teal : tile.item.insecure ? Theme.danger : Theme.gold
                font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold; font.letterSpacing: 0.8
            }
        }
        Bar {
            visible: tile.act.kind === "busy"
            anchors.bottom: parent.bottom; width: parent.width; height: 4; tint: Theme.teal
            value: tile.act.progress >= 0 ? tile.act.progress : 0.35
        }
    }

    Rectangle {
        anchors.fill: parent; color: "transparent"
        border.width: tile.hot ? 2 : 1
        border.color: tile.hot ? Theme.teal : Theme.lineA(0.14)
    }
    MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tile.clicked() }
}
