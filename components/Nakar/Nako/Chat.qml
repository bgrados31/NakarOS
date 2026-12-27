import QtQuick
import Nakar.Parts
import "Emphasis.js" as Emphasis

// What Nako says, the buttons to reply, and the field to write back. No background: sits in its bubble or inside the island. Uses the theme's colors and font.
Item {
    id: root
    required property var nakar
    readonly property var brain: nakar.mascot
    property var c: nakar.theme.colors
    readonly property var speech: brain.speech
    readonly property real fs: nakar.prefs.fontScale
    property bool open: true                 // currently visible
    readonly property alias typing: typist.typing
    readonly property alias mouthing: typist.mouthing
    Typing { id: typist; text: root.speech?.text ?? ""; turn: root.speech?.n ?? 0; open: root.open && root.speech !== null; instant: !root.nakar.prefs.animations; onBegan: root.brain.utter(text); onStressed: mark => root.brain.body?.stress(mark) }
    function shaped(n) { return Emphasis.rich(speech?.text ?? "", speech?.marks, n, c.accent) }
    function finish() { typist.finish(); brain.unutter() }
    readonly property bool writing: entry.activeFocus
    readonly property bool draft: entry.text !== ""
    property real most: 330 * Math.min(1.3, fs)
    readonly property real wanted: Math.max(brain.field ? 236 : (speech?.buttons.length ?? 0) > 2 ? most : 28, Math.min(most, Math.max(measure.implicitWidth, keys.implicitWidth) + 2))
    implicitHeight: stack.height
    function focusField() { Qt.callLater(() => { if (entry.visible) entry.forceActiveFocus() }) }
    onOpenChanged: if (open && brain.field) focusField()

    Text { id: measure; visible: false; textFormat: Text.StyledText; text: root.shaped(1e6); font: words.font }
    // While the pointer is on it, it does not leave
    HoverHandler { margin: 12; onHoveredChanged: root.brain.held = hovered }
    Component.onDestruction: if (brain) brain.held = false
    // One click finishes the sentence; another dismisses it
    MouseArea { anchors.fill: parent; anchors.margins: -12; onClicked: if (root.typing) root.finish(); else if (!root.speech?.keep && !root.brain.field) root.brain.quietDown() }
    Column {
        id: stack
        width: parent.width; spacing: 12
        Item {
            visible: root.speech !== null && root.speech.text !== ""
            width: parent.width; height: full.implicitHeight
            Text { id: full; opacity: 0; width: parent.width; textFormat: Text.StyledText; text: root.shaped(1e6); wrapMode: Text.WordWrap; font: words.font }
            Text { id: words; width: parent.width; text: root.shaped(typist.shown); textFormat: Text.StyledText; wrapMode: Text.WordWrap; color: root.c.text; font { family: root.nakar.theme.font; pixelSize: Math.round(15 * root.fs); weight: 500 } }
        }
        // How far along the task is
        Rectangle {
            visible: root.brain.errands.busy && root.brain.errands.progress >= 0 && root.speech !== null
            width: parent.width; height: 6; radius: 3; color: Qt.alpha(root.c.text, .14)
            Rectangle { width: Math.max(6, parent.width * root.brain.errands.progress); height: 6; radius: 3; color: root.c.accent; Behavior on width { enabled: root.nakar.prefs.animations; NumberAnimation { duration: 200 } } }
        }
        // Listening: shows how much signal is coming in
        Row {
            id: ear
            visible: root.brain.voice.listening
            height: 30; spacing: 12
            Row {
                anchors.verticalCenter: parent.verticalCenter; spacing: 4
                Repeater {
                    model: [.45, .8, 1, .7, .5]
                    Rectangle {
                        required property real modelData
                        anchors.verticalCenter: parent.verticalCenter
                        width: 5; radius: 2.5; height: 6 + root.brain.voice.level * .22 * modelData
                        color: root.brain.voice.heard ? root.c.accent : root.c.muted
                        Behavior on height { enabled: root.nakar.prefs.animations; NumberAnimation { duration: 90 } }
                    }
                }
            }
            Text { anchors.verticalCenter: parent.verticalCenter; text: root.brain.voice.heard ? qsTr("I hear you…") : qsTr("Listening…"); color: root.c.text; font: words.font }
        }
        Flow {
            id: keys
            visible: (root.speech?.buttons.length ?? 0) > 0
            width: parent.width; spacing: 8
            Repeater {
                model: root.speech?.buttons ?? []
                Rectangle {
                    id: key
                    required property var modelData
                    width: word.implicitWidth + 28; height: Math.round(34 * Math.max(1, root.fs)); radius: Math.min(height / 2, root.nakar.theme.radius)
                    color: modelData.main ? root.c.accent : Qt.alpha(root.c.text, over.containsMouse ? .14 : .08)
                    Text { id: word; anchors.centerIn: parent; text: key.modelData.text; color: key.modelData.main ? root.c.onAccent : root.c.text; font { family: root.nakar.theme.font; pixelSize: Math.round(14 * root.fs); weight: 600 } }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.brain.press(key.modelData.id) }
                }
            }
        }
        Rectangle {
            visible: root.brain.field
            width: parent.width; height: Math.round(38 * Math.max(1, root.fs)); radius: Math.min(height / 2, root.nakar.theme.radius)
            color: Qt.alpha(root.c.text, .06); border { width: entry.activeFocus ? 2 : 1; color: entry.activeFocus ? root.c.accent : Qt.alpha(root.c.text, .16) }
            HoverHandler { cursorShape: Qt.IBeamCursor }
            TextInput {
                id: entry
                property int back: -1
                anchors { fill: parent; leftMargin: 14; rightMargin: mike.width + 8 }
                verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                color: root.c.text; selectionColor: root.c.accent; selectedTextColor: root.c.onAccent; font: words.font
                onTextEdited: root.brain.touch()
                onAccepted: { const t = text; text = ""; back = -1; root.brain.ask(t) }
                Keys.onEscapePressed: root.brain.quietDown()
                Keys.onUpPressed: { const l = root.brain.heard; if (back < l.length - 1) { back++; text = l[back] } }
                Keys.onDownPressed: { const l = root.brain.heard; back = Math.max(-1, back - 1); text = back < 0 ? "" : l[back] }
                Text { anchors { left: parent.left; verticalCenter: parent.verticalCenter } visible: !entry.text; text: qsTr("Ask me something…"); color: root.c.muted; font: words.font }
            }
            Rectangle {
                id: mike
                anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
                width: parent.height - 8; height: width; radius: Math.min(height / 2, root.nakar.theme.radius)
                color: root.brain.voice.listening ? root.c.accent : Qt.alpha(root.c.text, talk.containsMouse ? .12 : 0)
                VIcon { anchors.centerIn: parent; name: "mic"; size: 18; color: root.brain.voice.listening ? root.c.onAccent : root.c.text }
                MouseArea { id: talk; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.brain.listen() }
            }
        }
    }
}
