// Quick window switcher in Tide (Alt+Tab): glass island with live thumbnails and quick close.
import QtQuick
import Quickshell
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    readonly property var items: nakar.switcherList
    readonly property int cur: nakar.switcherIndex
    readonly property real cardW: Math.min(248, Math.max(168, (width - 110) / Math.max(1, Math.min(items.length, 5))))
    readonly property real cardH: Math.round(cardW * 0.66) + 52
    Kirigami.Theme.inherit: false; Kirigami.Theme.textColor: c.text

    Crystal {
        anchors.fill: parent
        nakar: root.nakar
        screen: root.QsWindow.window?.screen
        drops: [island]
        tint: Qt.alpha(root.c.surface, root.nakar.wallpaper.fog(.74))
        melt: 32; bevel: 18
    }

    Droplet {
        id: island
        nakar: root.nakar
        anchors.centerIn: parent
        width: Math.min(parent.width - 48, Math.max(280, strip.contentWidth + 40))
        height: root.cardH + 74
        radius: 34
        MouseArea { anchors.fill: parent }

        ListView {
            id: strip
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 20; bottomMargin: 50 }
            height: root.cardH
            orientation: ListView.Horizontal
            spacing: 12
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: root.items
            currentIndex: root.cur
            onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)

            delegate: Item {
                id: card
                required property var modelData
                required property int index
                readonly property bool chosen: index === root.cur
                width: root.cardW
                height: root.cardH

                Rectangle {
                    anchors.fill: parent
                    radius: 22
                    color: Theme.fade(Theme.panel, card.chosen ? .88 : zone.containsMouse ? .62 : .36)
                    border { width: card.chosen ? 2.5 : 1; color: card.chosen ? Theme.red : Theme.lineA(.14) }
                    Behavior on color { ColorAnimation { duration: 110 } }

                    // Live thumbnail (PipeWire or ScreenShot2)
                    Rectangle {
                        id: frame
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 10 }
                        height: root.cardH - 54
                        radius: 14
                        clip: true
                        color: Theme.creamA(.08)

                        Kirigami.Icon {
                            anchors.centerIn: parent
                            width: 44; height: 44
                            source: card.modelData.icon
                            opacity: thumb.has ? 0 : .78
                        }
                        Loader {
                            id: thumb
                            readonly property bool has: status === Loader.Ready && !!item && item.has
                            anchors { fill: parent; margins: 2 }
                            active: root.nakar.switcherOpen
                            source: root.nakar.windows.thumb
                            onLoaded: {
                                item.nakar = root.nakar
                                item.uuid = Qt.binding(() => card.modelData.uuid)
                                item.active = Qt.binding(() => root.nakar.switcherOpen)
                            }
                        }
                    }

                    // Bottom header: icon + title
                    Item {
                        anchors { left: parent.left; right: close.left; bottom: parent.bottom; leftMargin: 12; rightMargin: 4; bottomMargin: 8 }
                        height: 30
                        Kirigami.Icon { id: ico; width: 20; height: 20; anchors.verticalCenter: parent.verticalCenter; source: card.modelData.icon }
                        Say {
                            anchors { left: ico.right; leftMargin: 8; right: parent.right; verticalCenter: parent.verticalCenter }
                            text: card.modelData.title || card.modelData.app
                            size: 13; strong: card.chosen ? 660 : 540
                        }
                    }

                    MouseArea {
                        id: zone
                        anchors.fill: parent
                        hoverEnabled: true
                        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                        cursorShape: Qt.PointingHandCursor
                        onEntered: root.nakar.switcherIndex = card.index
                        onClicked: e => {
                            if (e.button === Qt.MiddleButton) root.nakar.closeSwitcherItem(card.modelData.uuid)
                            else { root.nakar.switcherIndex = card.index; root.nakar.commitSwitcher() }
                        }
                    }

                    RoundButton {
                        id: close
                        anchors { right: parent.right; bottom: parent.bottom; rightMargin: 8; bottomMargin: 7 }
                        size: 30; icon: "close"; danger: true
                        opacity: zone.containsMouse || card.chosen || hot ? 1 : 0
                        tip: qsTr("Close")
                        onClicked: root.nakar.closeSwitcherItem(card.modelData.uuid)
                    }
                }
            }
        }

        Item {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 24; rightMargin: 24; bottomMargin: 12 }
            height: 28
            Say {
                anchors { left: parent.left; right: track.left; rightMargin: 14; verticalCenter: parent.verticalCenter }
                text: root.items[root.cur] ? (root.items[root.cur].title || root.items[root.cur].app) : ""
                strong: 620; size: 14
            }
            Say {
                id: track
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                quiet: true; size: 12
                text: qsTr("Del closes · Esc cancels")
            }
        }
    }
}
