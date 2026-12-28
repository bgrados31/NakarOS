// What the system asks for before doing something that needs permission: what for, and the password. `request` is the flow of polkit.
// With `finger` (one is known), sending nothing asks for it on the reader: nix/finger.nix.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Column {
    id: root
    required property var request
    property string user: ""
    property bool finger: false
    property bool reading: false         // waiting for a finger
    property bool unknown: false         // it was not one of the known ones
    property bool done: false            // accepted: the lock opens
    property bool gone: false            // and then it leaves
    property bool wrong: false
    property bool caps: false
    property var given: null             // what was typed, until it is asked for or answered
    readonly property bool asked: request?.isResponseRequired ?? false
    readonly property bool busy: given !== null || done
    // whose password it is, when it is not that of whoever is here
    readonly property var who: request?.selectedIdentity ?? null
    readonly property string owner: who && who.string !== user ? who.displayName || who.string || "" : ""
    readonly property string prompt: String(request?.inputPrompt ?? "").replace(/[:：\s]+$/, "")
    spacing: 16

    readonly property bool mine: finger && owner === ""          // only one's own finger is known
    function send() { if (field.text === "") return touch(); if (busy) return; wrong = unknown = false; given = field.text; hand() }
    function touch() { if (!mine || busy) return; wrong = unknown = false; reading = true; given = ""; hand() }
    function hand() { if (given === null || !asked) return; const v = given; field.text = ""; sent = true; request.submit(v) }
    property bool sent: false
    onAskedChanged: { if (sent && asked) { sent = false; given = null; reading = false } else hand(); if (asked) field.input.forceActiveFocus() }
    onRequestChanged: { given = null; sent = false; wrong = unknown = reading = false; field.text = ""; seen.on = false; turn.angle = 0; if (request) field.input.forceActiveFocus() }
    onDoneChanged: if (done) opens.start()
    Component.onCompleted: field.input.forceActiveFocus()
    Connections {
        target: root.request
        function onAuthenticationFailed() { root.wrong = !root.reading; root.unknown = root.reading; root.reading = false; root.given = null; root.sent = false; field.text = ""; field.input.forceActiveFocus(); if (!Theme.plain) no.restart() }
    }

    Row {
        spacing: 16
        Item {        // the lock: it says no with its head, and opens
            id: lock
            width: 48; height: 48
            Rectangle { anchors.fill: parent; radius: Theme.r(24); color: Theme.fade(Theme.red, .16) }
            Fingerprint { visible: root.reading && !root.done; anchors.centerIn: parent; size: 32; progress: 1 }
            Item {
                id: shape
                visible: !root.reading || root.done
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
    Column {
        width: parent.width; spacing: 8
        TextField {
            id: field
            width: parent.width; room: 36; enabled: !root.busy
            hint: root.prompt === "" || /passw|contrase/i.test(root.prompt) ? qsTr("Password") : root.prompt
            input.echoMode: seen.on || root.request?.responseVisible ? TextInput.Normal : TextInput.Password
            input.inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
            onTextChanged: if (text !== "") root.wrong = false
            onAccepted: root.send()
            onCancelled: root.request?.cancelAuthenticationRequest()
            Connections {
                target: field.input.Keys
                function onPressed(e) {
                    if (e.key === Qt.Key_CapsLock) root.caps = false
                    else if (e.text.length === 1 && e.text.toLowerCase() !== e.text.toUpperCase()) root.caps = (e.text === e.text.toUpperCase()) !== !!(e.modifiers & Qt.ShiftModifier)
                }
            }
            RoundButton { id: seen; visible: !root.request?.responseVisible; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } size: 32; icon: "eye"; tip: qsTr("Show password"); onClicked: on = !on }
        }
        Say {        // its place is always there: nothing moves when it speaks
            width: parent.width; height: 18; size: 13; verticalAlignment: Text.AlignVCenter
            readonly property string said: root.request?.supplementaryMessage ?? ""
            color: root.wrong || root.unknown || !root.reading && said !== "" && root.request?.supplementaryIsError ? Theme.danger : Theme.muted
            text: root.reading ? qsTr("Put your finger on the reader") : root.unknown ? qsTr("That finger was not recognized") : root.wrong ? qsTr("That is not the password. Try again") : said !== "" ? said : root.caps ? qsTr("Caps Lock is on") : ""
        }
    }
    Item {
        width: parent.width; height: 42
        RoundButton { visible: root.mine; size: 42; soft: true; icon: "finger"; label: root.width >= 340 ? qsTr("Use the finger") : ""; tip: label ? "" : qsTr("Use the finger"); on: root.reading; enabled: !root.busy || root.reading; onClicked: root.touch() }
        Row {
        anchors.right: parent.right; spacing: 8
        RoundButton { size: 42; soft: true; label: qsTr("Cancel"); onClicked: root.request?.cancelAuthenticationRequest() }
        RoundButton { size: 42; filled: true; label: root.busy && !root.done && !root.reading ? qsTr("Checking…") : qsTr("Allow"); enabled: field.text !== "" && !root.busy || root.done; onClicked: root.send() }
        }
    }
}
