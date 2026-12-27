// Conversation with `nakar service`: brightness, night light, clipboard, session, and keep awake.
// One connection per theme that reports its state, and another for sending requests.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    readonly property string path: Quickshell.env("XDG_RUNTIME_DIR") + "/nakar-shell.sock"
    property var state: ({})
    // the service takes a moment to come up; if missing, retry with increasing backoff
    property bool there: false
    property int wait: 400
    Socket {
        id: probe
        path: root.path; connected: true
        onConnectionStateChanged: { root.there = connected; if (connected) root.wait = 400; else again.start() }
        onError: again.start()
    }
    Timer { id: again; interval: root.wait; onTriggered: { root.wait = Math.min(60000, root.wait * 2); probe.connected = true } }
    signal failed(string what, string error)
    function call(name, args) {
        caller.pending = caller.pending.concat(["call " + name + " " + JSON.stringify(Object.assign({id: ++caller.count}, args)) + "\n"])
        caller.names[caller.count] = name
        if (caller.connected) caller.empty(); else caller.connected = true
    }
    component Topic: Socket {
        id: topic
        required property string name
        property bool wanted: true
        path: root.path; connected: root.there && wanted
        onConnectionStateChanged: if (connected) { write("subscribe " + name + "\n"); flush() }
        parser: SplitParser { onRead: line => { try { const s = Object.assign({}, root.state); s[topic.name] = JSON.parse(line); root.state = s } catch (e) {} } }
    }
    Topic { name: "nightlight" }
    Topic { name: "clipboard" }
    Topic { name: "brightness" }
    Topic { name: "awake" }
    Topic { name: "session" }
    Topic { name: "leaving" }
    Topic { name: "care" }
    // The keys that repeat while held down. What it says on connecting already happened
    signal held(string action, bool again)
    Socket {
        id: keys
        property bool fresh: true
        path: root.path; connected: root.there
        onConnectionStateChanged: if (connected) { fresh = true; write("subscribe held\n"); flush() }      // untranslated
        parser: SplitParser { onRead: line => { if (keys.fresh) { keys.fresh = false; return } try { const k = JSON.parse(line); root.held(k.action, k.again) } catch (e) {} } }
    }
    property bool networking: false     // the address and the shared network are read only while somebody looks at them
    Topic { name: "network"; wanted: root.networking }
    property bool warning: false        // the heat and the disks, only if somebody is going to say it
    Topic { name: "warnings"; wanted: root.warning }
    property bool locking: false        // Caps Lock and Num Lock
    Topic { name: "locks"; wanted: root.locking }
    property bool measuring: false      // the load is measured only while somebody looks at it
    Topic { name: "load"; wanted: root.measuring }
    Socket {
        id: caller
        property var pending: []
        property var names: ({})
        property int count: 0
        path: root.path
        function empty() { for (const line of pending) write(line); pending = []; flush() }
        onConnectionStateChanged: if (connected) empty()
        parser: SplitParser { onRead: line => { try { const r = JSON.parse(line); if (!r.ok) root.failed(caller.names[r.id] ?? "", r.error); delete caller.names[r.id] } catch (e) {} } }
    }
}
