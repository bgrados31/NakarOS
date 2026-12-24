// Nako with the user's accounts, if connected in Settings › Mascot: their AI agent and GitHub PRs.
// Outside this, Nako sends nothing anywhere. The agent replies with text: it does not touch files or run actions on the computer.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root
    required property var nakar
    required property var brain
    readonly property var cfg: brain.cfg.agent
    readonly property bool connected: cfg.kind !== "" && (cfg.kind !== "other" || cfg.command !== "")
    readonly property string name: ({claude: "Claude", codex: "Codex"})[cfg.kind] ?? qsTr("your agent")   // untranslated: names
    property bool trusted: false             // answered "always" in this session
    readonly property bool busy: asking.running || reviewing.running

    // ── ask what Nako does not know ──
    function consult(text) {
        if (asking.running) return brain.say(qsTr("I'm still on the last one"))
        if (cfg.ask && !trusted) return brain.say(qsTr("I don't know that. Shall I ask %1? I'll send only that sentence").arg(name), {asks: true,
            buttons: [{id: "yes", text: qsTr("Ask"), main: true}, {id: "always", text: qsTr("Always")}, {id: "no", text: qsTr("No")}],     // untranslated: ids
            then: id => { if (id === "no") return brain.quietDown(); if (id === "always") trusted = true; send(text) }})
        send(text)
    }
    function send(text) {
        asking.text = text; asking.running = true
        brain.think(qsTr("Let me ask…"))
    }
    Process {
        id: asking
        property string text: ""
        command: [root.nakar.bin, "agent", "question", root.cfg.kind]
        environment: ({NAKAR_AGENT_COMMAND: root.cfg.command})
        stdinEnabled: true
        onStarted: { write(text + "\n"); stdinEnabled = false }
        stdout: StdioCollector { onStreamFinished: root.answered(text, "") }
        onExited: stdinEnabled = true
    }
    function parse(t) { try { return JSON.parse(t) } catch (e) { return {error: qsTr("That didn't work. Try again")} } }
    function answered(t, url) {
        const r = parse(t), keys = []
        brain.thought(!r.error)
        if (r.file) keys.push({id: "read", text: url ? qsTr("Read the review") : qsTr("Read it all"), main: true})
        if (url) keys.push({id: "open", text: qsTr("Open the PR"), main: !r.file})
        brain.offer(r.error ?? r.text, keys, id => { Quickshell.execDetached(["xdg-open", id === "read" ? r.file : url]); brain.quietDown() })
    }

    // ── review a PR ──
    function review(url) {
        if (!connected) return brain.say(qsTr("To review code, connect your agent in Settings › Mascot"))
        if (reviewing.running) return brain.say(qsTr("I'm still on the last one"))
        reviewing.url = url; reviewing.running = true
        brain.say(qsTr("I'm taking it to %1. I'll tell you when it's done").arg(name))
    }
    Process {
        id: reviewing
        property string url: ""
        command: [root.nakar.bin, "agent", "review", root.cfg.kind, url]
        environment: ({NAKAR_AGENT_COMMAND: root.cfg.command})
        stdout: StdioCollector { onStreamFinished: root.answered(text, reviewing.url) }
    }

    // ── GitHub ──
    readonly property bool watching: brain.enabled && brain.cfg.notify.github && brain.online
    property var then: null                  // the user asked for it: reply to them directly
    Timer { interval: 300000; repeat: true; running: root.watching; triggeredOnStart: true; onTriggered: root.look() }
    function look() { if (!github.running) github.running = true }
    function ask(f) { then = f; github.running = true; brain.think(qsTr("Let me look…")) }
    Process {
        id: github
        command: [root.nakar.bin, "agent", "github"]
        stdout: StdioCollector {
            onStreamFinished: {
                const r = root.parse(text), f = root.then
                root.then = null
                if (f) { root.brain.thought(!r.error); return r.error ? root.brain.offer(r.error, []) : f(r) }
                if (!r.error) root.news(r.notices)
            }
        }
    }
    function short(t) { return t.length > 46 ? t.slice(0, 44).trim() + "…" : t }
    // Only what has not been reported yet. The first time it does not dump everything: it says how many are waiting
    function news(list) {
        const known = brain.memory.github, ids = list.map(a => a.id)
        const wait = list.filter(a => a.kind === "review").length
        if (!known) { if (!wait || tell("prWait", [wait], null)) brain.remember({github: ids}); return }
        const fresh = list.filter(a => !known.includes(a.id))
        if (!fresh.length) { if (known.length !== ids.length) brain.remember({github: ids}); return }
        const a = fresh[0], many = fresh.length > 2
        const kind = ({review: "prReview", fails: "prFails", approved: "prApproved", changes: "prChanges", conflict: "prConflict"})[a.kind]
        const done = many ? tell("prSeveral", [fresh.length], null) : tell(kind, a.kind === "review" ? [a.author ?? "", short(a.title)] : [short(a.title)], a)
        if (done) brain.remember({github: many ? ids : ids.filter(i => known.includes(i) || i === a.id)})
    }
    function tell(kind, args, a) {
        const keys = [{id: "open", text: a ? qsTr("Open") : qsTr("Open GitHub"), main: true}]
        if (a && connected && a.kind !== "approved") keys.push({id: "review", text: qsTr("You review it")})
        keys.push({id: "later", text: qsTr("Later")})
        return brain.moment(kind, args, {need: 0, every: 0, come: true, act: a?.kind === "approved" ? "celebrate" : "point", buttons: keys, then: id => {
            if (id === "review") return review(a.url)
            if (id === "open") Quickshell.execDetached(["xdg-open", a ? a.url : "https://github.com/pulls"])
            brain.quietDown()
        }})
    }
    function summary() {
        ask(r => {
            const n = t => r.notices.filter(a => a.kind === t).length, bits = []
            if (n("review")) bits.push(qsTr("%1 to review").arg(n("review")))
            if (n("fails")) bits.push(qsTr("%1 with failing checks").arg(n("fails")))
            if (n("changes")) bits.push(qsTr("%1 with changes requested").arg(n("changes")))
            if (n("conflict")) bits.push(qsTr("%1 with conflicts").arg(n("conflict")))
            if (n("approved")) bits.push(qsTr("%1 already approved").arg(n("approved")))
            brain.offer(bits.length ? qsTr("On GitHub you have: %1").arg(bits.join(", ")) : qsTr("Nothing pending on GitHub. Calm seas"), bits.length ? [{id: "open", text: qsTr("Open GitHub"), main: true}] : [],
                id => { Quickshell.execDetached(["xdg-open", "https://github.com/pulls"]); brain.quietDown() })
        })
    }
    function choose() {
        if (!connected) return review("")
        ask(r => {
            if (!r.mine.length) return brain.offer(qsTr("You have no open PRs"), [])
            if (r.mine.length === 1) return review(r.mine[0].url)
            brain.offer(qsTr("Which one shall I review?"), r.mine.slice(0, 4).map((p, i) => ({id: p.url, text: short(p.title), main: !i})), id => review(id))
        })
    }
}
