import QtQuick
import Nakar.Parts
import Nakar.Widgets

WidgetCard {
    id: root
    readonly property bool light: w.nakar.quality === "light"
    readonly property real esc: Math.max(0.7, Math.min(2, Math.min(width / 380, height / 116)))
    margin: Math.round(16 * Math.min(1.25, Math.max(0.75, esc)))

    Column {
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
        spacing: Math.round(10 * root.esc)
        readonly property real fieldTall: Math.round(42 * root.esc)

        // Command field
        Rectangle {
            id: field
            width: parent.width
            height: Math.min(parent.fieldTall, Math.max(30, root.height - root.margin * 2 - Math.round(28 * root.esc)))
            radius: Math.min(root.w.nakar.theme.radius, height / 2)
            color: Theme.fade(root.c.raised, root.w.nakar.theme.night ? 0.88 : 0.94)
            border {
                width: input.activeFocus ? 1.5 : 1
                color: input.activeFocus ? root.c.accent : Theme.fade(root.c.text, root.w.nakar.theme.night ? 0.18 : 0.14)
            }
            Behavior on border.color { enabled: !root.light; ColorAnimation { duration: 120 } }

            VIcon {
                id: ic
                anchors { left: parent.left; leftMargin: Math.round(12 * root.esc); verticalCenter: parent.verticalCenter }
                name: "terminal"
                size: Math.round(16 * root.esc)
                color: root.c.accent
            }

            Text {
                visible: input.text.length === 0
                anchors {
                    left: ic.right; leftMargin: Math.round(8 * root.esc)
                    right: send.left; rightMargin: Math.round(6 * root.esc)
                    verticalCenter: parent.verticalCenter
                }
                text: qsTr("Type a command…")
                color: Theme.fade(root.c.muted, 0.78)
                elide: Text.ElideRight
                font { family: root.family; pixelSize: Math.round(13 * root.esc) }
            }

            HoverHandler { cursorShape: Qt.IBeamCursor }
            TextInput {
                id: input
                anchors {
                    left: ic.right; leftMargin: Math.round(8 * root.esc)
                    right: send.left; rightMargin: Math.round(6 * root.esc)
                    top: parent.top; bottom: parent.bottom
                }
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                selectByMouse: true
                color: root.c.text
                selectionColor: root.c.accent
                selectedTextColor: root.c.onAccent
                font { family: root.family; pixelSize: Math.round(13 * root.esc); weight: 500 }
                onAccepted: {
                    root.w.execute(text)
                    text = ""
                }
                Keys.onUpPressed: {
                    const prev = root.w.browseHistory(1)
                    if (prev !== "") { text = prev; cursorPosition = text.length }
                }
                Keys.onDownPressed: {
                    const sig = root.w.browseHistory(-1)
                    text = sig
                    cursorPosition = text.length
                }
            }

            Rectangle {
                id: send
                anchors { right: parent.right; rightMargin: Math.round(5 * root.esc); verticalCenter: parent.verticalCenter }
                width: Math.max(22, parent.height - Math.round(10 * root.esc))
                height: width; radius: width / 2
                color: input.text.trim().length > 0
                    ? root.c.accent
                    : (maEnv.containsMouse ? Theme.fade(root.c.text, 0.12) : Theme.fade(root.c.text, 0.06))
                Behavior on color { enabled: !root.light; ColorAnimation { duration: 120 } }
                VIcon {
                    anchors.centerIn: parent
                    name: "forward"
                    size: Math.round(14 * root.esc)
                    color: input.text.trim().length > 0 ? root.c.onAccent : root.c.muted
                }
                MouseArea {
                    id: maEnv
                    anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        root.w.execute(input.text)
                        input.text = ""
                    }
                }
            }
        }

        // One-line reply
        Text {
            width: parent.width
            elide: Text.ElideRight
            text: root.w.response || root.w.examples
            color: root.w.response
                ? (root.w.failure ? root.c.accent : root.c.text)
                : root.c.muted
            font { family: root.family; pixelSize: Math.round(12 * root.esc); weight: root.w.response ? 600 : 400 }
        }
    }
}
