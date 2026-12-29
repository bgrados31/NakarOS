// A made-up polkit: it asks for the password "pearl". `nakar desktop` is not involved: the steps call it with `ipc keeper ask "MESSAGE"`.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    property var flow: null
    property string last: ""
    property bool reader: false          // the person has taught a finger
    component Flow: QtObject {
        id: flow
        property string message: ""
        property string inputPrompt: "Password: "       // untranslated
        property bool isResponseRequired: false
        property bool responseVisible: false
        property string supplementaryMessage: ""
        property bool supplementaryIsError: false
        property var selectedIdentity: ({string: "ana", displayName: "Ana"})
        signal authenticationSucceeded()
        signal authenticationFailed()
        signal authenticationRequestCancelled()
        property string typed: ""
        // As the real one: what is sent when nothing is asked gets lost
        function submit(value) { if (!isResponseRequired) { root.last = "lost"; return } typed = value; isResponseRequired = false; looks.restart() }
        property int tries: 0
        function touched(known) { if (known) { root.last = "accepted"; authenticationSucceeded(); root.flow = null } else { root.last = "unknown"; supplementaryMessage = "nakar:unknown " + ++tries } }
        function stopped() { root.last = "stopped"; isResponseRequired = true }
        function cancelAuthenticationRequest() { root.last = "cancelled"; authenticationRequestCancelled(); root.flow = null }
        property Timer looks: Timer {
            interval: 500
            onTriggered: {
                if (flow.typed === "pearl") { root.last = "accepted"; flow.authenticationSucceeded(); root.flow = null }
                else { root.last = "wrong"; flow.authenticationFailed(); if (!root.reader) flow.isResponseRequired = true }       // with a finger known, it goes back to waiting for one
            }
        }
        property Timer starts: Timer { interval: 150; running: true; onTriggered: if (root.reader) flow.supplementaryMessage = "nakar:ready"; else flow.isResponseRequired = true }
    }
    function stops(name) { root.flow?.stopped() }
    Component { id: one; Flow {} }
    IpcHandler {
        target: "keeper"
        function ask(message: string, who: string): void { root.last = "asked"; root.flow = one.createObject(root, {message: message, selectedIdentity: {string: who, displayName: who}}) }
        function teach(on: bool): void { root.reader = on }
        function finger(known: bool): void { root.flow?.touched(known) }
        function last(): string { return root.last }
    }
}
