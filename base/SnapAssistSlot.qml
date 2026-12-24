// Suggestions for the other half when snapping a window left or right (Snap Assist).
import QtQuick
import Quickshell
import Quickshell.Wayland
import org.kde.kirigami as Kirigami
import Nakar.Parts
import Nakar.Nacre

PanelWindow {
    id: root
    required property var nakar
    readonly property string side: nakar.snapAssistSide    // "" | "left" | "right"
    readonly property var c: nakar.theme.colors
    readonly property var candidates: nakar.windows.mru.filter(w => w.uuid !== nakar.windows.activeUuid && !w.minimized).slice(0, 8)

    visible: side !== "" && candidates.length > 0
    color: "transparent"
    anchors {
        top: true; bottom: true
        left: root.side === "left"
        right: root.side === "right"
    }
    margins { top: 58; bottom: 86; left: 8; right: 8 }
    implicitWidth: Math.min(640, Math.round((screen?.width ?? 1400) / 2) - 12)
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Ignore

    function pick(w) {
        const targetSide = root.side
        root.nakar.snapAssistSide = ""
        if (!w) return
        root.nakar.windows.activateUuid(w.uuid)
        tileAfter.side = targetSide
        tileAfter.restart()
    }

    Timer {
        id: tileAfter; interval: 140; property string side: ""
        onTriggered: if (side) root.nakar.windows.arrange(side, true)
    }

    MouseArea { anchors.fill: parent; onClicked: root.nakar.snapAssistSide = "" }

    Rectangle {
        anchors.fill: parent
        radius: Math.max(16, Math.min(28, root.nakar.theme.radius + 4))
        color: Qt.alpha(root.c.surface, 0.92)
        border { width: 1; color: Qt.alpha(root.c.text, 0.16) }

        Column {
            anchors { fill: parent; margins: 16 }
            spacing: 12

            Item {
                width: parent.width; height: 32
                Say {
                    anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                    title: true; size: 17
                    text: root.side === "right" ? qsTr("Pick a window for the right") : qsTr("Pick a window for the left")
                }
                RoundButton {
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    size: 32; icon: "close"; tip: qsTr("Close (Esc)")
                    onClicked: root.nakar.snapAssistSide = ""
                }
            }

            GridView {
                width: parent.width
                height: parent.height - 44
                clip: true
                cellWidth: Math.floor(width / (width > 420 ? 2 : 1))
                cellHeight: 92
                model: root.candidates
                delegate: Item {
                    id: card
                    required property var modelData
                    width: GridView.view.cellWidth; height: 84
                    Slab {
                        anchors { fill: parent; margins: 4 }
                        hot: ma.containsMouse
                    }
                    Row {
                        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; leftMargin: 16; rightMargin: 16 }
                        spacing: 12
                        Kirigami.Icon { width: 32; height: 32; anchors.verticalCenter: parent.verticalCenter; source: card.modelData.icon }
                        Column {
                            width: parent.width - 44; anchors.verticalCenter: parent.verticalCenter; spacing: 2
                            Say { width: parent.width; strong: 640; size: 14; text: card.modelData.title || card.modelData.app }
                            Say { width: parent.width; quiet: true; size: 12; text: card.modelData.app }
                        }
                    }
                    MouseArea {
                        id: ma
                        anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: root.pick(card.modelData)
                    }
                }
            }
        }
    }

    Shortcut { sequence: "Escape"; enabled: root.visible; onActivated: root.nakar.snapAssistSide = "" }
}
