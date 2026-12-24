// Neutral quick switcher (Alt+Tab). Works with any theme that does not provide its own view.
import QtQuick
import org.kde.kirigami as Kirigami
import Nakar.Parts

Item {
    id: root
    required property var nakar
    readonly property var c: nakar.theme.colors
    readonly property var items: nakar.switcherList
    readonly property int cur: nakar.switcherIndex
    readonly property real cardW: Math.min(230, Math.max(150, (width - 96) / Math.max(1, Math.min(items.length, 5))))
    readonly property real cardH: Math.round(cardW * 0.68) + 46

    Rectangle {
        id: box
        anchors.centerIn: parent
        width: Math.min(parent.width - 48, Math.max(260, strip.contentWidth + 32))
        height: root.cardH + 62
        radius: Math.max(12, root.nakar.theme.radius * 1.5)
        color: Qt.alpha(root.c.surface, 0.94)
        border { width: 1; color: root.c.line }
        MouseArea { anchors.fill: parent }

        ListView {
            id: strip
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 16; bottomMargin: 42 }
            height: root.cardH
            orientation: ListView.Horizontal
            spacing: 12
            clip: true
            model: root.items
            currentIndex: root.cur
            onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)

            delegate: Item {
                id: card
                required property var modelData
                required property int index
                readonly property bool selected: index === root.cur
                width: root.cardW
                height: root.cardH

                Rectangle {
                    anchors.fill: parent
                    radius: Math.max(8, root.nakar.theme.radius)
                    color: card.selected ? root.c.raised : Qt.alpha(root.c.raised, hover.containsMouse ? 0.6 : 0.25)
                    border { width: card.selected ? 2 : 1; color: card.selected ? root.c.accent : Qt.alpha(root.c.line, 0.6) }

                    Item {
                        id: preview
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 8 }
                        height: root.cardH - 46
                        clip: true
                        Rectangle {
                            anchors.fill: parent
                            radius: Math.max(4, root.nakar.theme.radius - 2)
                            color: Qt.alpha(root.c.text, 0.06)
                            Kirigami.Icon { anchors.centerIn: parent; width: 42; height: 42; source: card.modelData.icon; opacity: thumb.has ? 0 : 0.7 }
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
                    }

                    Row {
                        anchors { left: parent.left; right: closeBtn.left; bottom: parent.bottom; leftMargin: 10; rightMargin: 6; bottomMargin: 10 }
                        spacing: 8
                        Kirigami.Icon { width: 18; height: 18; anchors.verticalCenter: parent.verticalCenter; source: card.modelData.icon }
                        Text {
                            width: parent.width - 26
                            anchors.verticalCenter: parent.verticalCenter
                            text: card.modelData.title || card.modelData.app
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                            color: root.c.text
                            font { family: root.nakar.theme.font; pixelSize: 13; weight: card.selected ? Font.DemiBold : Font.Normal }
                        }
                    }

                    MouseArea {
                        id: hover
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

                    Rectangle {
                        id: closeBtn
                        anchors { right: parent.right; bottom: parent.bottom; rightMargin: 8; bottomMargin: 7 }
                        width: 24; height: 24; radius: 12
                        visible: hover.containsMouse || card.selected
                        color: closeArea.containsMouse ? "#d94343" : Qt.alpha(root.c.text, 0.12)
                        VIcon { anchors.centerIn: parent; size: 13; name: "close"; color: closeArea.containsMouse ? "#ffffff" : root.c.text }
                        MouseArea {
                            id: closeArea
                            anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                            onClicked: root.nakar.closeSwitcherItem(card.modelData.uuid)
                        }
                    }
                }
            }
        }

        Text {
            anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter; bottomMargin: 12 }
            text: root.items[root.cur] ? qsTr("%1  ·  Del closes  ·  Esc cancels").arg(root.items[root.cur].title || root.items[root.cur].app) : ""
            textFormat: Text.PlainText
            elide: Text.ElideRight
            width: Math.min(implicitWidth, parent.width - 36)
            color: root.c.muted
            font { family: root.nakar.theme.font; pixelSize: 12 }
        }
    }
}
