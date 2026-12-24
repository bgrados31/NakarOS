import QtQuick
import Nakar.Parts
import Nakar.Widgets

Item {
    id: root
    required property var w
    readonly property var c: w.nakar.theme.colors
    readonly property string family: w.nakar.theme.font
    readonly property bool light: w.nakar.quality === "light"
    readonly property bool night: w.nakar.theme.night
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 260, height / 240)))
    readonly property real margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    readonly property color background: {
        const base = w.tone === "accent"
            ? Theme.mix(c.surface, c.accent, night ? 0.30 : 0.20)
            : w.tone === "soft"
                ? Theme.mix(c.surface, c.accent, night ? 0.16 : 0.10)
                : c.raised
        return Theme.fade(base, light ? 1 : 0.94)
    }
    readonly property color edge: w.tone === "paper"
        ? Theme.fade(c.text, night ? 0.14 : 0.11)
        : Theme.fade(c.accent, night ? 0.40 : 0.28)

    Rectangle {
        anchors.fill: parent
        radius: root.w.nakar.theme.radius
        color: root.background
        border { width: 1; color: root.edge }
        Behavior on color { enabled: !root.light; ColorAnimation { duration: 150 } }
    }

    Item {
        anchors { fill: parent; margins: root.margin }

        // Cabecera
        Item {
            id: cab
            width: parent.width
            height: Math.round(24 * root.esc)

            Row {
                anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                spacing: Math.round(6 * root.esc)
                VIcon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "note"
                    size: Math.round(14 * root.esc)
                    color: root.c.accent
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("Note")
                    color: root.c.muted
                    font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: 650 }
                }
            }

            Rectangle {
                visible: root.w.body.length > 0
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                width: Math.round(22 * root.esc); height: width; radius: width / 2
                color: maClean.containsMouse ? Theme.fade(root.c.text, 0.12) : "transparent"
                Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }
                VIcon {
                    anchors.centerIn: parent
                    name: "erase"
                    size: Math.round(13 * root.esc)
                    color: root.c.muted
                }
                MouseArea {
                    id: maClean
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: { root.w.clean(); editor.forceActiveFocus() }
                }
            }
        }

        // Papel editable
        Flickable {
            id: preview
            anchors { left: parent.left; right: parent.right; top: cab.bottom; topMargin: Math.round(8 * root.esc); bottom: parent.bottom }
            contentWidth: width
            contentHeight: Math.max(height, editor.paintedHeight + Math.round(8 * root.esc))
            clip: true
            boundsBehavior: Flickable.StopAtBounds

            Text {
                visible: editor.text.length === 0
                width: parent.width
                text: qsTr("Write something here…")
                color: Theme.fade(root.c.muted, 0.72)
                wrapMode: Text.Wrap
                font { family: root.family; pixelSize: Math.round((root.w.big ? 19 : 14) * root.esc) }
            }

            TextEdit {
                id: editor
                width: preview.width
                height: Math.max(preview.height, paintedHeight + Math.round(8 * root.esc))
                wrapMode: TextEdit.Wrap
                selectByMouse: true
                color: root.c.text
                selectionColor: root.c.accent
                selectedTextColor: root.c.onAccent
                font { family: root.family; pixelSize: Math.round((root.w.big ? 19 : 14) * root.esc) }
                Component.onCompleted: text = root.w.body
                onTextChanged: if (text !== root.w.body) root.w.writeOut(text)
                Connections {
                    target: root.w
                    function onBodyChanged() {
                        if (editor.text !== root.w.body) editor.text = root.w.body
                    }
                }
            }
        }
    }
}
