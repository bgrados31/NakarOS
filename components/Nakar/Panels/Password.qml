// What the system asks for before doing something that needs permission: what for, and who one is. `request` is the flow of polkit.
// If the person has taught a finger, it is asked for first (nix/finger.nix says so: "nakar:ready"); writing, or the button, goes to the password.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var request
    property string user: ""
    property bool done: false            // accepted: the lock opens
    property bool gone: false            // and then it leaves
    property bool wrong: false
    property bool caps: false
    property var given: null             // what was typed, until it is asked for or answered
    property bool byHand: false          // the person prefers the password
    property bool unknown: false         // that finger is not one of the known ones
    signal stops(string name)            // the reader does not have to wait any longer
    readonly property bool asked: request?.isResponseRequired ?? false
    readonly property bool busy: given !== null || done
    readonly property string said: String(request?.supplementaryMessage ?? "")
    readonly property bool waits: said.startsWith("nakar:") && !asked && !done      // for a finger
    readonly property bool finger: waits && !byHand
    readonly property bool known: asked || waits || done || byHand                  // until then, nothing is said: it is a moment
    // whose password it is, when it is not that of whoever is here
    readonly property var who: request?.selectedIdentity ?? null
    readonly property string owner: who && who.string !== user ? who.displayName || who.string || "" : ""
    readonly property string prompt: String(request?.inputPrompt ?? "").replace(/[:：\s]+$/, "")
    spacing: 16

    function send() { if (field.text === "" || busy) return; wrong = false; given = field.text; hand() }
    function hand() { if (given === null || sent) return; if (!asked) { stop(); return } const v = given; field.text = ""; sent = true; request.submit(v) }
    function stop() { if (waits) stops(who?.string ?? user) }
    function toPassword() { byHand = true; stop(); field.input.forceActiveFocus() }
    function leave() { stop(); request?.cancelAuthenticationRequest() }
    property bool sent: false
    onSaidChanged: { if (said.startsWith("nakar:unknown")) { unknown = true; rests.restart(); graphic.wrong = true } Qt.callLater(hand) }
    Timer { id: rests; interval: 1800; onTriggered: { root.unknown = false; graphic.wrong = false } }
    // Never answered from inside the question: `asked` would not notice that it has been answered, and the next password would go out too soon
    onAskedChanged: { if (sent && asked) { sent = false; given = null } else Qt.callLater(hand); if (asked) field.input.forceActiveFocus() }
    onRequestChanged: { given = null; sent = false; wrong = unknown = byHand = false; field.text = ""; seen.on = false; turn.angle = 0; if (request) field.input.forceActiveFocus() }
    onDoneChanged: if (done) opens.start()
    Component.onCompleted: field.input.forceActiveFocus()
    Component.onDestruction: stop()
    Connections {
        target: root.request
        function onAuthenticationFailed() { if (root.sent) { root.wrong = root.byHand = true; field.text = ""; if (!Theme.plain) no.restart() } root.given = null; root.sent = false; field.input.forceActiveFocus() }
    }

    Row {
        spacing: 16
        Item {        // the lock: it says no with its head, and opens
            id: lock
            width: 48; height: 48
            Rectangle { anchors.fill: parent; radius: Theme.r(24); color: Theme.fade(Theme.red, .16) }
            Item {
                id: shape
                width: 20; height: 24; x: 14; y: 11
                Item {
                    id: shackle
                    x: 3; width: 14; height: 11; clip: true
                    transform: Rotation { id: turn; origin { x: 13; y: 11 } axis { x: 0; y: 0; z: 1 } angle: 0 }
                    Rectangle { width: 14; height: 22; radius: 7; color: "transparent"; border { width: 3; color: Theme.accentText } }
                }
                Rectangle { y: 10; width: 20; height: 14; radius: Theme.r(4); color: Theme.accentText }
            }
            SequentialAnimation {
                id: no
                NumberAnimation { target: shape; property: "x"; to: 8; duration: 60 }
                NumberAnimation { target: shape; property: "x"; to: 20; duration: 90 }
                NumberAnimation { target: shape; property: "x"; to: 10; duration: 80 }
                NumberAnimation { target: shape; property: "x"; to: 14; duration: 90; easing.type: Easing.OutCubic }
            }
            SequentialAnimation {
                id: opens
                NumberAnimation { target: turn; property: "angle"; to: 28; duration: Theme.plain ? 0 : 200; easing.type: Easing.OutBack }
                PauseAnimation { duration: Theme.plain ? 0 : 60 }
                ScriptAction { script: root.gone = true }
            }
        }
        Column {
            width: root.width - 64; spacing: 4; anchors.verticalCenter: parent.verticalCenter
            Say { width: parent.width; title: true; size: 20; text: qsTr("Confirm that it’s you") }
            Say { width: parent.width; visible: root.owner !== ""; quiet: true; size: 13; text: qsTr("With the password of %1").arg(root.owner) }
        }
    }
    Say { width: parent.width; visible: text !== ""; wrapMode: Text.Wrap; maximumLineCount: 5; lineHeight: 1.15; text: root.request?.message ?? "" }
    Item {
        width: parent.width; height: root.finger ? 180 : 68
        opacity: root.known ? 1 : 0
        Behavior on height { enabled: !Theme.plain; NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        Column {      // the finger, first
            width: parent.width; spacing: 12; visible: opacity > 0; opacity: root.finger ? 1 : 0
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 140 } }
            Fingerprint { id: graphic; anchors.horizontalCenter: parent.horizontalCenter; size: 144; rest: .85; progress: root.unknown ? 1 : 0 }
            Say { width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 14; strong: 580; color: root.unknown ? Theme.danger : Theme.cream; text: root.unknown ? qsTr("That finger was not recognized") : qsTr("Put your finger on the reader") }
        }
        Column {      // and the password. It is there, unseen, from the beginning: whoever starts to write is already writing it
            width: parent.width; spacing: 8; opacity: root.finger ? 0 : 1
            Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 140 } }
            TextField {
                id: field
                width: parent.width; room: 36; enabled: !root.busy
                hint: root.prompt === "" || /passw|contrase/i.test(root.prompt) ? qsTr("Password") : root.prompt
                input.echoMode: seen.on || root.request?.responseVisible ? TextInput.Normal : TextInput.Password
                input.inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                onTextChanged: if (text !== "") { root.wrong = false; if (root.finger) root.toPassword() }
                onAccepted: root.send()
                onCancelled: root.leave()
                Connections {
                    target: field.input.Keys
                    function onPressed(e) {
                        if (e.key === Qt.Key_CapsLock) root.caps = false
                        else if (e.text.length === 1 && e.text.toLowerCase() !== e.text.toUpperCase()) root.caps = (e.text === e.text.toUpperCase()) !== !!(e.modifiers & Qt.ShiftModifier)
                    }
                }
                RoundButton { id: seen; visible: !root.request?.responseVisible && !root.finger; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; tip: qsTr("Show password"); onClicked: on = !on }
            }
            Say {        // its place is always there: nothing moves when it speaks
                width: parent.width; height: 18; size: 13; verticalAlignment: Text.AlignVCenter
                readonly property string told: root.said.startsWith("nakar:") ? "" : root.said
                color: root.wrong || told !== "" && root.request?.supplementaryIsError ? Theme.danger : Theme.muted
                text: root.wrong ? qsTr("That is not the password. Try again") : told !== "" ? told : root.caps ? qsTr("Caps Lock is on") : ""
            }
        }
    }
    Row {
        anchors.right: parent.right; spacing: 8
        RoundButton { size: 42; soft: true; label: qsTr("Cancel"); onClicked: root.leave() }
        RoundButton { visible: root.finger; size: 42; soft: true; label: qsTr("Use the password"); onClicked: root.toPassword() }
        RoundButton { visible: !root.finger; size: 42; filled: true; label: root.busy && !root.done ? qsTr("Checking…") : qsTr("Allow"); enabled: field.text !== "" && !root.busy || root.done; onClicked: root.send() }
    }
}
