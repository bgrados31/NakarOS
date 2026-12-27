// Who it is for: a name, a password twice, and a color that is theirs, for their picture and for their Nako. Each field waits for the one before.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink

Item {
    id: step
    required property var app
    required property var face
    readonly property var pearl: face.pearl
    property bool naming: false          // changing what the computer is called
    readonly property bool named: app.person.trim() !== ""
    readonly property bool same: app.again !== "" && app.secret === app.again
    Line { x: step.pearl.cx - width / 2; y: step.pearl.cy - height / 2; title: true; size: step.pearl.r * 0.95; color: Ink.deep; text: (step.app.person.trim()[0] || "").toUpperCase() }
    Column {
        x: face.shape.cx - width / 2; y: face.shape.cy + face.shape.r * 1.17 + 26; width: 280; spacing: 16
        Row {
            anchors.horizontalCenter: parent.horizontalCenter; spacing: 14
            Repeater {
                model: Ink.tints
                Rectangle {
                    id: tint
                    required property var modelData
                    readonly property bool on: step.app.color === modelData[0]
                    readonly property var names: ({ coral: qsTr("Coral"), pearl: qsTr("Pearl"), mint: qsTr("Mint"), lilac: qsTr("Lilac"), honey: qsTr("Honey") })      // untranslated: Coral in several languages
                    width: 34; height: 34; radius: 17; activeFocusOnTab: true; scale: over.containsMouse ? 1.12 : 1
                    Behavior on scale { NumberAnimation { duration: 180; easing.type: Easing.OutBack } }
                    gradient: Gradient { GradientStop { position: 0; color: Qt.lighter(tint.modelData[1], 1.35) } GradientStop { position: 0.6; color: tint.modelData[1] } GradientStop { position: 1; color: Qt.darker(tint.modelData[1], 1.25) } }
                    Accessible.role: Accessible.RadioButton; Accessible.name: names[modelData[0]]; Accessible.checked: on
                    Keys.onSpacePressed: over.clicked(null)
                    Rectangle { visible: tint.on || tint.activeFocus; anchors { fill: parent; margins: -5 } radius: width / 2; color: "transparent"; border { width: 2; color: Ink.foam } }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { step.app.color = tint.modelData[0]; step.pearl.poke(0, 0); step.face.act("clap"); } }
                }
            }
        }
        Line { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; quiet: true; size: 14; text: qsTr("Your color: your picture and your Nako will have it") }
    }
    component Titled: Item {
        id: titled
        property string label: ""
        property string note: ""
        property color tone: Ink.dim
        default property alias box: hold.data
        width: 390; height: 84; opacity: enabled ? 1 : 0.36
        Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 260 } }
        Line { x: 8; strong: 620; text: titled.label }
        Line { anchors { right: parent.right; rightMargin: 12 } size: 14; color: titled.tone; text: titled.note }
        Item { id: hold; y: 30; width: parent.width; height: 52 }
    }
    Column {
        x: parent.width / 2 + 10; y: 138; spacing: 18
        Titled { label: qsTr("Name", "person"); Field { id: name; width: parent.width; name: qsTr("Name", "person"); text: step.app.person; onTyped: t => { step.app.person = t; step.stir(); } onAccepted: if (step.named) secret.start() } }
        Titled {
            label: qsTr("Password"); enabled: step.named
            note: secret.caps && secret.input.activeFocus ? qsTr("Caps Lock is on") : !step.app.secret ? "" : step.face.strength < 0.4 ? qsTr("Weak") : step.face.strength < 0.75 ? qsTr("Fair", "password") : qsTr("Strong")
            tone: secret.caps && secret.input.activeFocus ? "#f7d28a" : step.face.strength < 0.4 ? Ink.bad : step.face.strength < 0.75 ? "#f7d28a" : Ink.good
            Field { id: secret; width: parent.width; secret: true; name: qsTr("Password"); text: step.app.secret; onTyped: t => { step.app.secret = t; step.stir(); } onAccepted: if (step.app.secret.length >= 4) again.start() }
        }
        Titled {
            label: qsTr("Repeat the password"); enabled: step.app.secret.length >= 4
            Field { id: again; width: parent.width; secret: true; eye: false; seen: secret.seen; name: qsTr("Repeat the password"); text: step.app.again; onTyped: t => { step.app.again = t; step.stir(); } onAccepted: step.app.next()
                VIcon { visible: step.same; anchors.verticalCenter: parent.verticalCenter; name: "check"; size: 20; color: Ink.good } }
        }
        Item {
            width: 390; height: 52
            Row {
                visible: !step.naming; x: 8; height: parent.height; spacing: 4
                Line { anchors.verticalCenter: parent.verticalCenter; quiet: true; text: qsTr("This computer will be called") }
                Tap { anchors.verticalCenter: parent.verticalCenter; bare: true; radius: 12; width: called.width + 20; height: 34; name: qsTr("Change the computer's name"); onClicked: { step.naming = true; host.start(); host.input.selectAll(); } Line { id: called; anchors.centerIn: parent; strong: 660; text: step.app.host } }
            }
            Field { id: host; visible: step.naming; width: parent.width; name: qsTr("Computer's name"); text: step.app.host; input.validator: RegularExpressionValidator { regularExpression: /[A-Za-z0-9-]{0,63}/ } onTyped: t => step.app.host = t; onAccepted: input.focus = false; onCancelled: input.focus = false
                input.onActiveFocusChanged: if (!input.activeFocus && step.naming) { step.app.host = step.app.host.replace(/^-+|-+$/g, "") || "nakaros"; step.naming = false; } }
        }
    }
    function stir() { pearl.poke((Math.random() - 0.5) * 0.7, (Math.random() - 0.5) * 0.7); }
    Component.onCompleted: if (!named) Qt.callLater(name.start)
}
