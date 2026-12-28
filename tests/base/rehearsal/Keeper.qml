// A made-up polkit: it asks for the password "pearl". `nakar desktop` is not involved: the steps call it with `ipc keeper ask "MESSAGE"`.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    property var flow: null
    property string last: ""
    property string bin: ""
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
        // With nothing, the reader: it waits until `keeper finger` says how it went
        function submit(value) { typed = value; isResponseRequired = false; if (value === "") root.last = "reading"; else looks.restart() }
        function touched(known) { if (known) { root.last = "accepted"; authenticationSucceeded(); root.flow = null } else { root.last = "unknown"; authenticationFailed(); isResponseRequired = true } }
        function cancelAuthenticationRequest() { root.last = "cancelled"; authenticationRequestCancelled(); root.flow = null }
        property Timer looks: Timer {
            interval: 500
            onTriggered: {
                if (flow.typed === "pearl") { root.last = "accepted"; flow.authenticationSucceeded(); root.flow = null }
                else { root.last = "wrong"; flow.authenticationFailed(); flow.isResponseRequired = true }
            }
        }
        property Timer starts: Timer { interval: 150; running: true; onTriggered: flow.isResponseRequired = true }
    }
    Component { id: one; Flow {} }
    IpcHandler {
        target: "keeper"
        function ask(message: string, who: string): void { root.last = "asked"; root.flow = one.createObject(root, {message: message, selectedIdentity: {string: who, displayName: who}}) }
        function bin(path: string): void { root.bin = path }
        function finger(known: bool): void { root.flow?.touched(known) }
        function last(): string { return root.last }
    }
}
