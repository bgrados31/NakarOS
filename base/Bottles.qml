// Messages in a bottle: picks up what washes ashore and, when possible, brings them in on a wave. Writing and reading them belongs to the "letter" panel.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var brain
    property var unread: []                  // {id, from, mine, opens, date}, unopened
    property var told: ({})                  // the ones already announced
    property var people: []                  // who shares this computer: {user, name}
    property string me: ""
    property var letter: null                // the one currently being read
    property var draft: ({})                 // {to, text, photo} used to open the blank sheet
    readonly property var next: unread.find(l => !told[l.id]) ?? null
    function from(l) { return l.mine ? qsTr("It's yours, from when you wrote it") : l.from ? qsTr("It's from %1").arg(l.from) : qsTr("It doesn't say who it's from") }

    function look() {
        tool.ask(["bottle", "collect"], o => {
            if (!o.ok) return
            root.unread = o.fresh
            soon.stop()
            if (o.next) { soon.interval = Math.max(1000, Math.min(12 * 3600000, o.next - Date.now() + 500)); soon.start() }
            root.bring()
        })
    }
    Timer { id: soon; onTriggered: root.look() }
    // If not possible right now, try again in a bit
    function bring() {
        const l = next
        if (!l) return
        again.restart()
        if (!brain.enabled || brain.blocked || brain.occupied || brain.speech || brain.game || brain.swept || brain.focus.on || nakar.notices.quiet || brain.locked || brain.out && brain.body?.busy) return
        told = Object.assign({}, told, {[l.id]: true}); again.stop()
        const show = () => {
            root.brain.prop_ = "bottle"
            root.brain.body?.act("receive")
            root.brain.offer(qsTr("A bottle has washed up! %1").arg(from(l)), [{id: "read", text: qsTr("Read note"), main: true}, {id: "later", text: qsTr("Later")}], id => {
                root.brain.prop_ = ""
                if (id === "read") return root.read(l.id)
                root.brain.say(qsTr("I'll keep it. Ask me any time: “read the bottle”"))
            })
        }
        // When there is room, the sea brings it in
        if (brain.clear && !brain.still && nakar.panel === "" && brain.wave(show)) return
        show()
    }
    Timer { id: again; interval: 45000; onTriggered: root.bring() }

    function read(id, cb) {
        tool.ask(["bottle", "read", id], o => {
            if (!o.ok) return root.brain.announce(o.error)
            root.unread = root.unread.filter(l => l.id !== id)
            if (root.brain.prop_ === "bottle") root.brain.prop_ = ""
            root.letter = o.letter
            if (cb) return cb()
            root.brain.quietDown(); if (root.brain.out) root.brain.home()
            root.nakar.show("letter", "read")
        })
    }
    // A `.bottle` file that arrived from another computer
    function openFile(path) {
        tool.ask(["bottle", "open", path], o => {
            if (!o.ok) return root.nakar.mascot.announce(o.error)
            root.told = Object.assign({}, root.told, {[o.id]: true})
            root.read(o.id)
        })
    }
    function open() { if (unread.length) read(unread[0].id); else nakar.show("letter", "list") }
    // Who: by name, username, or the start of either
    function person(who) { const f = t => nakar.apps.fold(t), q = f(who); return q ? people.find(p => f(p.name) === q || f(p.user) === q) ?? people.find(p => f(p.name).startsWith(q) || f(p.user).startsWith(q)) ?? null : null }
    function write(to, text, photo) {
        meet(() => {
            const p = to === "me" ? null : person(to)
            root.draft = {to: to === "me" ? "me" : p ? p.user : "", name: p ? "" : to === "me" ? "" : to, text: text || root.draft.text || "", photo: photo || root.draft.photo || "", paper: root.draft.paper}
            root.brain.quietDown()
            root.nakar.show("letter", "write")
        })
    }
    function meet(f) { tool.ask(["bottle", "people"], o => { if (o.ok) { root.people = o.people; root.me = o.me } if (f) f() }) }
    function send(o, cb) {
        tool.ask(["bottle", "send"], r => {
            cb(r)
            if (!r.ok) return
            root.nakar.panel = ""
            root.look()
            const file = r.file ?? ""
            root.brain.after0(300, () => {
                root.brain.offer(file ? qsTr("The letter is on your desktop: “%1”. Send it however you like and it'll open on another NakarOS").arg(file.split("/").pop()) : r.a === "me" ? qsTr("Splash! I'll bring it to you when it's time") : qsTr("Splash! %1 will get it on signing in").arg(r.a),
                    file ? [{id: "show", text: qsTr("Show where it is"), main: true}, {id: "no", text: qsTr("Okay")}] : [], id => { if (id === "show") Quickshell.execDetached([root.nakar.bin, "show", file]); root.brain.quietDown() })
                root.brain.body?.act("launch")
            })
        }, o)
    }
    // Most recently used photos, kept handy while writing
    property var photos: []
    function lookPhotos() { if (!album.running) album.running = true }
    Process {
        id: album
        command: [root.nakar.bin, "recent", "list", "60"]
        stdout: StdioCollector { onStreamFinished: { try { root.photos = JSON.parse(text).filter(f => /^image\/(jpeg|png|webp|avif|heic|gif)$/.test(f.mime)).slice(0, 10).map(f => f.path) } catch (e) { root.photos = [] } } }
    }
    function list(cb) { tool.ask(["bottle", "list"], o => cb(o.ok ? o.letters : [])) }
    function toss(id, cb) { tool.ask(["bottle", "discard", id], () => { root.unread = root.unread.filter(l => l.id !== id); if (cb) cb() }) }
    Tool { id: tool; bin: root.nakar.bin }

    Timer { interval: 9000; running: true; onTriggered: root.meet(() => { root.ready = true; root.look() }) }
    // The shore: where the other user leaves them. Only its owner can see it
    readonly property string shore: (Quickshell.env("NAKAR_BOTTLES") || "/var/lib/nakar/bottles") + "/" + Quickshell.env("USER")
    readonly property string mine: (Quickshell.env("XDG_DATA_HOME") || Quickshell.env("HOME") + "/.local/share") + "/nakar/bottles"
    property bool ready: false               // the folders exist now: before that they cannot be watched
    Watch { folder: root.ready ? "file://" + root.shore : ""; nameFilters: ["*.bottle"]; onArrived: settle.restart() }
    Watch { folder: root.ready ? "file://" + root.mine : ""; nameFilters: ["*.json"]; onArrived: settle.restart() }
    Timer { id: settle; interval: 900; onTriggered: root.look() }
}
