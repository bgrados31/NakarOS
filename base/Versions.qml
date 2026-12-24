// New versions of NakarOS: Nako tells when there is one, when it is ready and what the one just put on brought.
// Looking for them, downloading and preparing is done by `nakar-look` and `nakar-update` (nix/update.nix); Settings shows everything.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var brain              // Mascot.qml
    readonly property var nakar: brain.nakar
    readonly property string folder: Quickshell.env("NAKAR_VERSIONS_DIR") || "/etc/nakar"
    property string current: ""
    property var now: ({})                   // {state, to, important, summary, version, when}
    property var brought: []                 // what this version and the earlier ones brought
    property var pending: null               // {key, text, buttons, then, done}: waits for a good moment
    property int tries: 0
    readonly property bool wanted: brain.cfg.notify.updates

    function words(all) { return all?.[Qt.locale().name.split("_")[0]] ?? all?.en }
    function settings() { nakar.launch("settings", "system") }
    function start() { Quickshell.execDetached([nakar.bin, "settings", "system", "update"]) }
    function update() {
        start()
        brain.say(brain.line("updating"))
        brain.after(5000, () => { if (!brain.occupied) brain.quietDown() })
    }

    // What there is to say, from most to least urgent; each thing once
    function think() {
        if (!settled.done || !wanted) { pending = null; return }
        const m = brain.memory, to = now.to ?? "", later = {id: "no", text: qsTr("Later")}
        const close = () => brain.quietDown()
        if (now.state === "ready") {
            const key = to + "·" + (now.version ?? "")
            return tell(m.version === key || {key: "ready " + key, kind: "version", args: [], act: "celebrate", buttons: [{id: "restart", text: qsTr("Restart now"), main: true}, later],
                then: k => { close(); if (k === "restart") nakar.system.session.go("reboot") }, done: () => brain.remember({version: key})})
        }
        if (now.state === "failed")
            return tell(m.failed === now.when || {key: "failed " + now.when, kind: "updateFailed", args: [], buttons: [{id: "see", text: qsTr("See why"), main: true}, later],
                then: k => { close(); if (k === "see") settings() }, done: () => brain.remember({failed: now.when})})
        if (now.state === "available") {
            const again = m.offered === to && Date.now() - (m.offeredAt ?? 0) < 3 * 86400000
            const see = {id: "see", text: qsTr("See what changes"), main: now.important === true}
            return tell(again || {key: "available " + to, kind: now.important ? "updateImportant" : "update", args: [to, words(now.summary) ?? ""],
                buttons: now.important ? [see, later] : [{id: "update", text: qsTr("Update"), main: true}, see, later],
                then: k => { if (k === "update") return update(); close(); if (k === "see") settings() }, done: () => brain.remember({offered: to, offeredAt: Date.now()})})
        }
        if (current && m.running !== current) {
            const here = brought.find(r => r.version === current)
            if (!m.running || !here) { brain.remember({running: current}); return tell(true) }
            return tell({key: "running " + current, kind: "updated", args: [current, words(here.text)?.summary ?? ""], act: "celebrate", buttons: [{id: "see", text: qsTr("See what's new"), main: true}, {id: "no", text: qsTr("Okay")}],
                then: k => { close(); if (k === "see") settings() }, done: () => brain.remember({running: current})})
        }
        tell(true)
    }
    function tell(what) {
        if (what === true) { pending = null; return }
        if (pending?.key !== what.key) tries = 0
        pending = what
        speak()
    }
    function speak() {
        const p = pending
        if (!p) return
        const text = brain.line(p.kind, ...p.args)
        if (brain.enabled) {
            if (!brain.moment(p.kind, [], {text: text, every: 0, need: 0, come: true, act: p.act, buttons: p.buttons, then: p.then})) {
                // Busy, or not to be disturbed: it can wait, but not forever
                if (nakar.notices.quiet || ++tries < 30) return
                notice(text, p)
            }
        } else notice(text, p)
        pending = null
        p.done()
    }
    function notice(text, p) {
        nakar.notices.raise({id: "nakar-version", app: "NakarOS", appId: "org.nakar.nako", icon: "org.nakar.nako", title: "NakarOS", body: text, urgent: false, actions: p.buttons.filter(b => b.id !== "no").map(b => ({id: b.id, text: b.text}))},
            key => { if (key === "update") start(); else if (key === "default") settings(); else if (p.buttons.some(b => b.id === key)) p.then(key) })
    }

    onWantedChanged: think()
    Timer { id: settled; property bool done: false; interval: 9000; running: true; onTriggered: { done = true; root.think() } }
    Timer { interval: 60000; repeat: true; running: settled.done && root.pending !== null; onTriggered: root.speak() }
    // Left for later: brought up again after a few days
    Timer { interval: 6 * 3600000; repeat: true; running: settled.done && root.now.state === "available"; onTriggered: root.think() }

    FileView {
        id: file
        path: Quickshell.env("NAKAR_UPDATE_STATE") || "/run/nakar/update.json"
        printErrors: false; watchChanges: true
        onFileChanged: reload()
        onLoaded: { try { root.now = JSON.parse(text()) } catch (e) { return } root.think() }
    }
    // It does not exist until something is looked for, and what does not exist cannot be watched
    Timer { interval: 60000; repeat: true; running: !file.loaded; onTriggered: file.reload() }
    FileView { path: root.folder + "/version"; printErrors: false; onLoaded: root.current = text().trim() }
    FileView { path: root.folder + "/releases.json"; printErrors: false; onLoaded: { try { root.brought = JSON.parse(text()) } catch (e) {} } }
}
