import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import ".."
import "../FormatStore.js" as FS
import "StoreTheme.js" as ST

// Featured hero banner: screenshot (or category tier gradient), gold double frame with corner brackets,
// app icon beside display title, category + monthly installs, gold status tag, summary,
// primary cream button + square details button, and manual selection tabs along the bottom.
Item {
    id: banner
    required property var app
    property var spots: []
    property int pick: 0
    readonly property var feat: spots.length ? spots[Math.min(pick, spots.length - 1)] : null
    readonly property var tier: ST.tierOf(feat ? (feat.category || "") : "", Theme)
    readonly property var act: feat ? app.actionState(feat) : ({ kind: "none", label: "", icon: "", can: false, progress: -1 })
    readonly property bool narrowB: width < 640
    readonly property real stackedHeight: textCol.y + textCol.height + 16 + 50 + (spots.length > 1 ? 70 : 24)
    clip: true

    // every eight seconds the next one, while somebody is looking and the pointer is not on it
    Timer {
        interval: 8000; repeat: true
        running: banner.visible && banner.spots.length > 1 && banner.Window.active && !bannerMouse.containsMouse
        onTriggered: banner.pick = (banner.pick + 1) % banner.spots.length
    }

    Rectangle { anchors.fill: parent; color: ST.bar(Theme) }
    Item {
        anchors.fill: parent
        anchors.margins: 1
        clip: true
        AppArt {
            id: art
            anchors.fill: parent
            app: banner.app
            sourceUrl: banner.feat ? (banner.feat.capture || "") : ""
            decodeWidth: 1100
            fillMode: Image.PreserveAspectCrop
            opacity: status === Image.Ready ? 0.85 : 0
            Behavior on opacity { NumberAnimation { duration: 300 } }
            scale: bannerMouse.containsMouse ? 1.015 : 1
            Behavior on scale { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } }
        }
        // Fallback when no screenshot is available: category tier gradient
        Rectangle {
            anchors.fill: parent
            visible: art.status !== Image.Ready
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: banner.tier[1] }
                GradientStop { position: 1; color: banner.tier[0] }
            }
        }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: Theme.fade(ST.bar(Theme), 0.94) }
                GradientStop { position: 0.45; color: Theme.fade(ST.bar(Theme), 0.58) }
                GradientStop { position: 0.8; color: Theme.fade(ST.bar(Theme), 0.1) }
            }
        }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0.55; color: "transparent" }
                GradientStop { position: 1; color: Theme.fade(ST.bar(Theme), 0.8) }
            }
        }
        MouseArea {
            id: bannerMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: if (banner.feat) banner.app.openApp(banner.feat)
        }
    }

    // Gold frame with corner brackets and top trapezoid tab
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.55) }
    Rectangle { anchors.fill: parent; anchors.margins: 10; color: "transparent"; border.width: 1; border.color: Theme.fade(Theme.gold, 0.35) }
    Shape {
        anchors.fill: parent
        anchors.margins: 10
        ShapePath {
            strokeWidth: 2
            strokeColor: Theme.fade(Qt.darker(Theme.gold, 1.1), 0.75)
            fillColor: "transparent"
            capStyle: ShapePath.FlatCap
            joinStyle: ShapePath.MiterJoin
            PathSvg {
                readonly property real w: Math.max(40, banner.width - 20)
                readonly property real hh: Math.max(40, banner.height - 20)
                path: "M0 18 V0 H18 M" + (w - 18) + " 0 H" + w + " V18 M" + w + " " + (hh - 18) + " V" + hh + " H" + (w - 18) + " M18 " + hh + " H0 V" + (hh - 18)
            }
        }
        ShapePath {
            strokeWidth: -1
            fillColor: Theme.fade(Qt.darker(Theme.gold, 1.1), 0.6)
            PathSvg {
                readonly property real c: (banner.width - 20) / 2
                path: "M" + (c - 70) + " 0 H" + (c + 70) + " L" + (c + 64) + " 4 H" + (c - 64) + " Z"
            }
        }
    }

    // Text block, top left
    Column {
        id: textCol
        x: banner.narrowB ? 20 : 34
        y: 26
        spacing: 0
        width: banner.narrowB ? banner.width - 40 : Math.min(560, banner.width * 0.5)
        visible: !!banner.feat
        Row {
            spacing: 8
            Text {
                text: qsTr("Featured").toUpperCase()
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 12
                font.weight: Font.Medium
                font.letterSpacing: 0.5
            }
            Rectangle { width: 1; height: 11; color: Theme.lineA(0.5); anchors.verticalCenter: parent.verticalCenter }
            Text {
                text: "#%1 %2".arg(banner.pick + 1).arg(qsTr("Popular").toUpperCase())
                color: Theme.gold
                font.family: Theme.ui
                font.pixelSize: 12
                font.weight: Font.Medium
                font.letterSpacing: 0.5
            }
        }
        Item { width: 1; height: 8 }
        Row {
            width: parent.width
            spacing: 14
            AppArt {
                id: featIcon
                anchors.verticalCenter: parent.verticalCenter
                width: banner.width < 420 ? 40 : 56
                height: width
                app: banner.app
                sourceUrl: banner.feat ? (banner.feat.icon || "") : ""
                fallbackText: banner.feat ? (banner.feat.name || "?") : ""
                tint: banner.tier[2]
                diamondFallback: true
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                anchors.verticalCenterOffset: 3
                width: Math.max(40, textCol.width - featIcon.width - 14)
                elide: Text.ElideRight
                text: banner.feat ? banner.feat.name.toUpperCase() : ""
                color: Theme.cream
                font.family: Theme.display
                font.pixelSize: banner.width < 420 ? 40 : 60
            }
        }
        Item { width: 1; height: 6 }
        Row {
            spacing: 10
            Text {
                text: banner.feat ? (banner.feat.nameCategory || "").toUpperCase() : ""
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 13
                font.weight: Font.DemiBold
                anchors.verticalCenter: parent.verticalCenter
            }
            VIcon {
                visible: banner.feat && banner.feat.popularity > 0 && banner.width >= 300
                anchors.verticalCenter: parent.verticalCenter
                name: "home"
                size: 14
                color: Theme.cream
            }
            Text {
                visible: banner.feat && banner.feat.popularity > 0 && banner.width >= 300
                text: banner.feat && banner.feat.popularity > 0 ? ("%1 %2".arg(FS.shortNum(banner.feat.popularity).toUpperCase()).arg(qsTr("This month").toUpperCase())) : ""
                color: Theme.cream
                font.family: Theme.ui
                font.pixelSize: 13
                font.weight: Font.Medium
                anchors.verticalCenter: parent.verticalCenter
            }
        }
        Item { width: 1; height: 12 }
        GoldTag {
            visible: text !== ""
            text: !banner.feat ? ""
                : banner.app.updatesMap[banner.feat.id] ? qsTr("Update available").toUpperCase()
                : banner.app.installedMap[banner.feat.id] ? qsTr("In your library").toUpperCase()
                : banner.feat.verified ? qsTr("Verified", "one app").toUpperCase() : ""
        }
        Item { width: 1; height: 14 }
        Text {
            width: Math.min(380, textCol.width)
            wrapMode: Text.WordWrap
            lineHeight: 1.15
            maximumLineCount: 3
            elide: Text.ElideRight
            visible: !banner.narrowB && banner.height > 320
            text: banner.feat ? (banner.feat.summary || "") : ""
            color: Theme.creamA(0.9)
            font.family: Theme.ui
            font.pixelSize: 13
        }
    }

    // Primary cream button + square details eye button
    Row {
        id: buyRow
        visible: !!banner.feat
        x: banner.narrowB ? textCol.x : banner.width - width - 44
        y: banner.narrowB ? textCol.y + textCol.height + 16 : banner.height * 0.66 - height
        spacing: 14
        readonly property bool roomy: banner.width >= 260
        CreamButton {
            width: banner.narrowB ? Math.min(240, banner.width - 2 * buyRow.x - (buyRow.roomy ? 64 : 0)) : 240
            height: 50
            text: (banner.act.label || qsTr("Install")).toUpperCase()
            icon: banner.act.icon || ""
            progress: banner.act.progress === undefined ? -1 : banner.act.progress
            enabled: !!banner.act.can
            onClicked: if (banner.feat) banner.app.primaryAction(banner.feat)
        }
        Item {
            visible: buyRow.roomy
            width: 50
            height: 50
            Rectangle {
                anchors.fill: parent
                color: "transparent"
                border.width: 1
                border.color: Theme.creamA(sideMouse.containsMouse ? 0.95 : 0.7)
            }
            Rectangle {
                anchors.fill: parent
                anchors.margins: 4
                color: sideMouse.containsMouse ? Theme.white : Theme.cream
                Behavior on color { ColorAnimation { duration: 120 } }
                VIcon { anchors.centerIn: parent; name: "eye"; size: 20; color: Theme.nav }
            }
            MouseArea {
                id: sideMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: if (banner.feat) banner.app.openApp(banner.feat)
            }
        }
    }

    // Bottom tabs (a still highlight: nothing moves between one and the next)
    Row {
        visible: banner.spots.length > 1
        anchors.horizontalCenter: parent.horizontalCenter
        y: banner.height - 58
        spacing: 10
        Repeater {
            model: banner.spots
            delegate: Item {
                id: tab
                required property var modelData
                required property int index
                readonly property bool on: index === banner.pick
                width: Math.min(170, (banner.width - 40 - (banner.spots.length - 1) * 10) / banner.spots.length)
                height: 34
                Text {
                    visible: tab.width >= 64
                    width: Math.min(implicitWidth, tab.width)
                    elide: Text.ElideRight
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: tab.modelData.name.toUpperCase()
                    color: tab.on ? ST.tealHi(Theme) : tabMouse.containsMouse ? Theme.white : Theme.cream
                    font.family: Theme.ui
                    font.pixelSize: 12
                    font.weight: Font.Medium
                    font.letterSpacing: 0.5
                }
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: 3
                    color: Theme.creamA(0.35)
                    Rectangle { visible: tab.on; width: parent.width; height: parent.height; color: ST.tealHi(Theme) }
                }
                MouseArea {
                    id: tabMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: banner.pick = tab.index
                }
            }
        }
    }
}
