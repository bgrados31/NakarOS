// The window that asks for the password when the system needs permission. It covers the screen and takes the keyboard, so that nothing else reads
// what is typed. It is the same in every theme, with its colors: a password is not something to be asked for in a different way each time.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Panels

Scope {
    id: root
    required property var nakar
    Keeper { id: keeper }
    // Whether a finger can be used, asked each time: the person may have just taught one
    property bool finger: false
    Process {
        id: asks
        command: [keeper.bin || root.nakar.bin, "settings", "account", "finger", "{}"]      // the tests have a made-up one
        stdout: StdioCollector { onStreamFinished: { try { root.finger = JSON.parse(text).ready === true } catch (e) {} } }
    }
    readonly property var flow: keeper.flow
    property var request: null           // the one being shown: it stays for a moment after being accepted, to say so
    onFlowChanged: {
        if (flow) { asks.running = true; leaves.stop(); request = flow; nakar.panel = ""; nakar.aside = ""; nakar.launcherOpen = false }
        else if (request && !leaves.running) request = null
    }
    Connections {
        target: root.request
        function onAuthenticationSucceeded() { leaves.restart() }
        function onAuthenticationRequestCancelled() { root.request = null }
    }
    Timer { id: leaves; interval: Theme.plain ? 0 : 420; onTriggered: root.request = root.flow }

    LazyLoader {
        active: root.request !== null
        PanelWindow {
            id: window
            color: "transparent"
            anchors { top: true; bottom: true; left: true; right: true }
            exclusionMode: ExclusionMode.Ignore
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.namespace: "nakar-password"
            WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
            Rectangle {
                id: veil
                anchors.fill: parent; color: "black"; opacity: leaves.running ? 0 : .42
                property bool here: false
                Component.onCompleted: here = true
                Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 260 } }
            }
            MouseArea { anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.AllButtons; onWheel: e => e.accepted = true }      // nothing behind is touched
            Rectangle {
                anchors.centerIn: parent
                width: Math.min(420, window.width - 32); height: ask.implicitHeight + 48
                radius: Theme.angular ? 0 : Math.max(20, root.nakar.theme.radius); color: Theme.nav
                border { width: 1; color: Theme.lineA(.12) }
                opacity: !veil.here || leaves.running && ask.gone ? 0 : 1; scale: veil.here || Theme.plain ? 1 : .96
                Behavior on opacity { enabled: !Theme.plain; NumberAnimation { duration: 180 } }
                Behavior on scale { enabled: !Theme.plain; NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
                Password { id: ask; x: 24; y: 24; width: parent.width - 48; request: root.request; user: root.nakar.system.about.user; finger: root.finger; done: leaves.running }
            }
        }
    }
}
